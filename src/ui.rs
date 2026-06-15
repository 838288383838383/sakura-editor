use floem::prelude::*;

pub fn file_tree() -> impl IntoView {
    let items: Vec<&str> = vec![
        "src/",
        "  main.rs",
        "  editor.rs",
        "  ai.rs",
        "  syntax.rs",
        "  ui.rs",
        "  sakura.rs",
        "Cargo.toml",
        "README.md",
    ];

    let list: Vec<_> = items.into_iter().map(|item| {
        let item_name = item.to_string();
        label(move || item_name.clone())
            .style(|s| s
                .padding(4.0)
                .padding_left(16.0)
            )
    }).collect();

    v_stack((
        label(|| "EXPLORER".to_string())
            .style(|s| s
                .font_size(11.0)
                .color(Color::rgb8(150, 150, 150))
                .padding(8.0)
            ),
        list.into_view()
            .style(|s| s
                .flex_col()
            ),
    ))
    .style(|s| s
        .width(250.0)
        .height_full()
        .background(Color::rgb8(25, 25, 25))
        .border_right(1.0)
        .border_color(Color::rgb8(50, 50, 50))
    )
}

pub fn status_bar() -> impl IntoView {
    h_stack((
        label(|| "main".to_string())
            .style(|s| s
                .padding(4.0)
                .padding_left(8.0)
                .color(Color::rgb8(204, 204, 204))
            ),
        label(|| "UTF-8".to_string())
            .style(|s| s
                .padding(4.0)
                .color(Color::rgb8(150, 150, 150))
            ),
        label(|| "Ln 1, Col 1".to_string())
            .style(|s| s
                .padding(4.0)
                .color(Color::rgb8(150, 150, 150))
            ),
        label(|| "Sakura v0.1.0".to_string())
            .style(|s| s
                .padding(4.0)
                .padding_right(8.0)
                .color(Color::rgb8(255, 183, 197))
            ),
    ))
    .style(|s| s
        .width_full()
        .height(24.0)
        .background(Color::rgb8(0, 122, 204))
        .items_center()
    )
}

pub fn tab_bar() -> impl IntoView {
    h_stack((
        make_tab("main.rs", true),
        make_tab("editor.rs", false),
        make_tab("ai.rs", false),
    ))
    .style(|s| s
        .height(35.0)
        .background(Color::rgb8(37, 37, 37))
        .border_bottom(1.0)
        .border_color(Color::rgb8(50, 50, 50))
        .items_center()
        .gap(1.0)
        .padding_left(4.0)
    )
}

fn make_tab(name: &str, active: bool) -> impl IntoView {
    let name = name.to_string();
    let bg = if active { Color::rgb8(30, 30, 30) } else { Color::rgb8(37, 37, 37) };
    let border = if active { Color::rgb8(0, 122, 204) } else { Color::rgba8(0, 0, 0, 0) };

    label(move || name.clone())
        .style(move |s| s
            .padding(8.0)
            .padding_left(12.0)
            .padding_right(12.0)
            .background(bg)
            .border_top(2.0)
            .border_color(border)
            .color(if active { Color::rgb8(255, 255, 255) } else { Color::rgb8(150, 150, 150) })
            .font_size(13.0)
        )
}
