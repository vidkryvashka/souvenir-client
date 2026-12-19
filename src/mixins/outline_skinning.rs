fn outline_skinning() -> ::core::ops::ControlFlow<bool> {
    if mod_souvenir::sharp_outline_active() {
        ::core::ops::ControlFlow::Break(false)
    } else {
        ::core::ops::ControlFlow::Continue(())
    }
}
