//! Dates: how R stores and works with dates, for beginners. A start -
//! tiles to come.
use crate::components::InfoButton;
use dioxus::prelude::*;

const DATES_INFO: &str = r#"A date in R is not text but a value of its own kind, the Date. R stores it as the number of days since 1 January 1970, and shows it as year, month and day, such as 2024-03-15.

Because R knows it is a date, you can do sums with it: subtract two dates to get the number of days between them, add 7 to get the same day next week, sort dates in time order, and draw them along the bottom of a plot.

Dates read from a file usually arrive as text. as.Date() turns them into real dates. It expects year, month and day separated by minus signs; for any other order, such as day, month and year, you tell it the format. Sys.Date() gives today's date.

The most common beginner mistake is to leave dates as text. Every sum with them then fails, and dates written day first sort by the day: 02-03-2024 ends up before 20-12-2023."#;

#[component]
pub fn Dates() -> Element {
    rsx! {
        div { class: "flex flex-col gap-6",
            div {
                div { class: "flex items-center gap-2",
                    h1 { class: "text-2xl font-semibold", "Dates" }
                    InfoButton { title: "Dates", body: DATES_INFO }
                }
                p { class: "text-sm text-base-content/70",
                    "Days on the calendar, which R can count with, sort and plot."
                }
            }
        }
    }
}
