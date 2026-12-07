// gpui-component makes the host embed the Windows manifest instead of gpui-fast.
fn main() -> Result<(), embed_resource::CompilationResult> {
    println!("cargo:rerun-if-changed=resources/windows");
    println!("cargo:rerun-if-changed=resources/icons/icon.ico");
    println!("cargo:rerun-if-changed=locales");
    embed_resource::compile("resources/windows/app.rc", embed_resource::NONE).manifest_required()
}
