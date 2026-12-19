use crate::app::Route;
use crate::components::ThemeToggle;
use dioxus::prelude::*;
use dioxus_router::Link;

#[component]
pub fn Header() -> Element {
    rsx! {
        // min-h-0 py-1.5: daisyUI's navbar holds 4rem whatever it contains;
        // this sizes the bar to its tallest item, the 2rem theme button.
        header { class: "navbar sticky top-0 z-10 min-h-0 border-b border-base-300 bg-base-100 px-4 py-1.5",
            div { class: "flex flex-1 items-center gap-3",
                Link { class: "text-xl font-semibold", to: Route::Home {}, "R" }
                nav { class: "ml-6 flex gap-4",
                    Link { class: "link link-hover", to: Route::Datatypes {}, "Datatypes" }
                    Link { class: "link link-hover", to: Route::Operators {}, "Operators" }
                    Link { class: "link link-hover", to: Route::Dates {}, "Dates" }
                    Link { class: "link link-hover", to: Route::Rules {}, "Rules" }
                    Link { class: "link link-hover", to: Route::Functions {}, "Functions" }
                    Link { class: "link link-hover", to: Route::Graphics {}, "Graphics" }
                    Link { class: "link link-hover", to: Route::Statistics {}, "Statistics" }
                    Link { class: "link link-hover", to: Route::Rstudio {}, "Rstudio" }
                }
            }
            div { class: "flex flex-1 items-center justify-end gap-3", ThemeToggle {} }
        }
    }
}
