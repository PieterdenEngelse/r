//! Prints every registered setting with the value the backend would use:
//! the environment's, else the default.

use r_backend::settings;

fn main() {
    for s in settings::SETTINGS {
        let v = settings::var(s.name).unwrap_or_default();
        println!("{}={v}", s.name);
    }
}
