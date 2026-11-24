use dioxus::prelude::*;
use platform::PlatformHandle;
use service_mesh::App;

#[component]
fn Root() -> Element {
    use_context_provider(PlatformHandle::detect);
    rsx! { App {} }
}

fn main() {
    console_error_panic_hook::set_once();
    dioxus::launch(Root);
}
