// SPDX-License-Identifier: GPL-3.0-or-later

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
    {
        const RESOURCE: &str = "packaging/windows/qalculite.res";
        let resource = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(RESOURCE);
        println!("cargo:rerun-if-changed={RESOURCE}");
        println!("cargo:rustc-link-arg-bin=qalculite={}", resource.display());
    }

    slint_build::compile_with_config(
        "src/modules/calculator/window.slint",
        slint_build::CompilerConfiguration::new()
            .with_style("fluent".into())
            .embed_resources(slint_build::EmbedResourcesKind::EmbedFiles),
    )
    .expect("failed to compile the calculator interface");
}
