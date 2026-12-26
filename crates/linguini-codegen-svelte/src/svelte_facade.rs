use linguini_codegen_ecmascript::{
    EcmaImport, EcmaImportBindings, EcmaModule, EcmaModuleKind, EcmaModuleOutput, EcmaNamedImport,
    EcmaReExport, EcmaStatement, RenderedEcmaModule,
};
pub fn compile_svelte_module(host: Option<&str>) -> RenderedEcmaModule {
    let mut module = EcmaModule::new(EcmaModuleOutput::new(
        EcmaModuleKind::JavaScript,
        "svelte.js",
        None,
    ));
    module.push_import(EcmaImport {
        specifier: "./index.js".into(),
        bindings: EcmaImportBindings::Namespace("runtime".into()),
    });
    module.push_import(EcmaImport::named(
        "./svelte-locale.svelte.js",
        vec![
            EcmaNamedImport::new("localeState", "localeState"),
            EcmaNamedImport::new("setLocale", "setLocale"),
        ],
    ));
    module.push_re_export(EcmaReExport::named(
        "./svelte-locale.svelte.js",
        vec![EcmaNamedImport::new("setLocale", "setLocale")],
    ));
    module.push_re_export(EcmaReExport::named(
        "./locale.js",
        vec![EcmaNamedImport::new("locales", "locales")],
    ));
    module.push_import(EcmaImport::named(
        crate::runtime_module(host),
        vec![EcmaNamedImport::new(
            "createLinguiniRune",
            "createLinguiniRune",
        )],
    ));
    module.push_statement(EcmaStatement::generated(crate::templates::render(
        "svelte/facade",
        minijinja::context! {},
    )));
    module.render(&[])
}
pub(crate) fn declaration(host: Option<&str>) -> RenderedEcmaModule {
    crate::templates::declaration(
        "svelte.d.ts",
        "svelte/facade_declarations",
        minijinja::context! {runtime=>crate::runtime_module(host)},
    )
}
