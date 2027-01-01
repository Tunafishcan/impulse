//! The bodies' shader, for every graphics API at once.

fn main() -> Result<(), String> {
    overlay_shader::build("src/models/body.wgsl")
}
