fn main() {
    // Compile the icon resource for Windows
    if cfg!(target_os = "windows") {
        embed_resource::compile("icon.rc");
    }
}