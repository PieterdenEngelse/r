//! Router, layout, and the chrome every page shares.
//!
//! The backend serves this bundle with a ServeDir that falls back to
//! index.html, so a client-side route survives a reload or a pasted link.
use crate::components::Header;
use crate::pages::{
    DatasetTopic, DatatypeTopic, Datatypes, Dates, Functions, Graphics, GraphicsStat, GraphicsTile,
    GraphicsTopic, Home, Operators, PageNotFound, Rstudio, Rules, Statistics, StatisticsTopic,
};
use dioxus::prelude::*;
use dioxus_router::{Outlet, Routable, Router};

#[derive(Routable, Clone, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(Layout)]
        #[route("/")]
        Home {},
        #[route("/datatypes")]
        Datatypes {},
        #[route("/datatypes/:topic")]
        DatatypeTopic { topic: String },
        #[route("/rules")]
        Rules {},
        #[route("/operators")]
        Operators {},
        #[route("/dates")]
        Dates {},
        #[route("/functions")]
        Functions {},
        #[route("/graphics")]
        Graphics {},
        #[route("/graphics/:topic")]
        GraphicsTopic { topic: String },
        #[route("/graphics/:topic/:tile")]
        GraphicsTile { topic: String, tile: String },
        #[route("/graphics/:topic/:tile/:fun")]
        GraphicsStat { topic: String, tile: String, fun: String },
        #[route("/statistics")]
        Statistics {},
        #[route("/statistics/:topic")]
        StatisticsTopic { topic: String },
        #[route("/statistics/data-set/:topic")]
        DatasetTopic { topic: String },
        #[route("/rstudio")]
        Rstudio {},
    #[end_layout]
    // After the layout's end so an unknown path gets a 404, not a blank page.
    #[route("/:..segments")]
    PageNotFound { segments: Vec<String> },
}

#[component]
pub fn App() -> Element {
    // The stored theme choice, or dark, applied once before the first paint.
    use_hook(crate::theme::restore);

    rsx! {
        document::Stylesheet { href: asset!("/assets/styling/output.css") }
        Router::<Route> {}
    }
}

#[component]
fn Layout() -> Element {
    rsx! {
        div { class: "flex min-h-screen flex-col bg-base-200 text-base-content",
            Header {}
            main { class: "min-w-0 flex-1 px-4 py-4", Outlet::<Route> {} }
        }
    }
}
