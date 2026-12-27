//! Tokio scheduling and stdio transport for the native host.
use super::*;
use std::io;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll};
use tokio::io::{AsyncRead, ReadBuf};
use tower_lsp_server::jsonrpc::Request;
use tower_lsp_server::Server;
use tower_service::Service;

#[derive(Debug, Default)]
pub struct NativeScheduler;
impl LspScheduler for NativeScheduler {
    fn spawn_after(&self, delay: Duration, task: LspTask) {
        tokio::spawn(async move {
            tokio::time::sleep(delay).await;
            task.await;
        });
    }
}

// tower-lsp reads the next frame even after dispatching exit. Return EOF
// before Tokio starts another blocking stdin read on the editor's open pipe.
struct UntilExit<T> {
    inner: T,
    exited: Arc<AtomicBool>,
}

impl<T: Service<Request>> Service<Request> for UntilExit<T> {
    type Response = T::Response;
    type Error = T::Error;
    type Future = T::Future;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, request: Request) -> Self::Future {
        if request.method() == "exit" && request.id().is_none() {
            self.exited.store(true, Ordering::Relaxed);
        }
        self.inner.call(request)
    }
}

impl<T: AsyncRead + Unpin> AsyncRead for UntilExit<T> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if self.exited.load(Ordering::Relaxed) {
            return Poll::Ready(Ok(()));
        }
        Pin::new(&mut self.inner).poll_read(cx, buf)
    }
}

pub async fn run_stdio() {
    let (stdin, stdout) = (tokio::io::stdin(), tokio::io::stdout());
    let (service, socket) = crate::server::native_service();
    let exited = Arc::new(AtomicBool::new(false));
    let stdin = UntilExit {
        inner: stdin,
        exited: exited.clone(),
    };
    let service = UntilExit {
        inner: service,
        exited,
    };
    Server::new(stdin, stdout, socket).serve(service).await;
}

pub use try_run_stdio_blocking as run_stdio_blocking;

pub fn try_run_stdio_blocking() -> io::Result<()> {
    let runtime = tokio::runtime::Runtime::new()?;
    runtime.block_on(run_stdio());
    Ok(())
}
