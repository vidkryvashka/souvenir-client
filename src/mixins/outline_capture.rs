fn outline_capture(vertices: &[Vertex], rgb: u32) -> ::core::ops::ControlFlow<()> {
    if !mod_souvenir::sharp_outline_active() {
        return ::core::ops::ControlFlow::Continue(());
    }
    mod_souvenir::push_sharp_outline_quads(vertices.iter().map(|v| (v.pos, v.uv)), rgb);
    ::core::ops::ControlFlow::Break(())
}
