//!  Muncoordinated, but better.

use leptos::prelude::*;
use muncoordinated2::App;

fn main() {
    _ = console_log::init_with_level(log::Level::Debug);
    console_error_panic_hook::set_once();

    mount_to_body(|| {
        view! { <App /> }
    })
}
