use slint_build::CompilerConfiguration;

fn main() {
    // Pinning the style keeps headless renders independent of the host platform style. It is set
    // here because the project file has no style key.
    let config = CompilerConfiguration::new().with_style("fluent-dark".into());
    slint_build::compile_with_config("ui", config).expect("compile the Slint UI in gui/ui");
}
