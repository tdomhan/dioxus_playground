use dioxus::prelude::*;

use components::DragDropRepro;

mod components;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    #[cfg(feature = "desktop")]
    use dioxus::desktop::use_window;
    #[cfg(feature = "desktop")]
    use_window().window.set_always_on_top(false);

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        DragDropRepro {}
    }
}
