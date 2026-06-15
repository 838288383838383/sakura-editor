mod editor;
mod ai;
mod ui;
mod syntax;
mod sakura;

use floem::prelude::*;
use editor::sakura_editor;
use ui::{file_tree, status_bar, tab_bar};

fn main() {
    floem::launch(create_window);
}

fn create_window() -> impl IntoView {
    let editor = sakura_editor("fn main() {\n    println!(\"Hello, Sakura!\");\n}\n");
    let ft = file_tree();
    let status = status_bar();
    let tabs = tab_bar();

    v_stack((
        tabs,
        h_stack((
            ft,
            v_stack((
                editor,
            ))
            .style(|s| s
                .flex_col()
                .flex_grow(1.0)
            ),
        ))
        .style(|s| s
            .flex_grow(1.0)
        ),
        status,
    ))
    .style(|s| s
        .width_full()
        .height_full()
        .flex_col()
        .background(Color::rgb8(30, 30, 30))
    )
}
