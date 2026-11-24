use dioxus::prelude::*;
use platform::PlatformHandle;
use service_mesh::App;

#[component]
fn Root() -> Element {
    use_context_provider(PlatformHandle::desktop);
    rsx! { App {} }
}

fn main() {
    dioxus::launch(Root);
}
