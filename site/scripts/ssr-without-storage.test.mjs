import assert from 'node:assert/strict';
import {registerHooks} from 'node:module';
import test from 'node:test';
import {createSsrServer} from './browser-host.mjs';
import {assertComputedMessages,assertHomepageMessages} from './ssr-messages.mjs';

// Keep Kit's module cache isolated from tests that require events after an await.
test('synchronous SSR isolates locales without async request storage', async () => {
  let intercepted = false;
  const hooks = registerHooks({
    resolve(specifier, context, next) {
      if (specifier === 'node:async_hooks' && context.parentURL?.includes('/@sveltejs/kit/')) {
        intercepted = true;
        throw new Error('AsyncLocalStorage unavailable');
      }
      return next(specifier, context);
    },
  });
  const server = await createSsrServer().finally(() => hooks.deregister());
  assert.ok(intercepted, 'Kit must exercise its synchronous request store');
  await Promise.all([assertComputedMessages(server), assertHomepageMessages(server)]);
});
