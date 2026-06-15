use floem::prelude::*;
use floem::views::text_editor;

pub fn sakura_editor(initial_text: &str) -> impl IntoView {
    let editor = text_editor(initial_text);

    let layout = v_stack((
        h_stack((
            label(|| "File".to_string()),
            label(|| "Edit".to_string()),
            label(|| "View".to_string()),
            label(|| "Go".to_string()),
            label(|| "Run".to_string()),
            label(|| "Terminal".to_string()),
            label(|| "Help".to_string()),
        ))
        .style(|s| s
            .background(Color::rgb8(30, 30, 30))
            .padding(8.0)
            .gap(16.0)
            .items_center()
        ),
        editor
            .style(|s| s
                .width_full()
                .height_full()
                .background(Color::rgb8(30, 30, 30))
                .color(Color::rgb8(204, 204, 204))
                .font_size(14.0)
            ),
    ))
    .style(|s| s
        .width_full()
        .height_full()
        .flex_col()
    );

    layout
}
