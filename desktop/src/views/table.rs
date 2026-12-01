use gpui::{Div, FontWeight, SharedString, colors::Colors, div, prelude::*, px};

/// A column title and its width; `None` takes the remaining space.
pub type Column = (SharedString, Option<f32>);

/// A header and rows with aligned columns.
pub fn table(columns: &[Column], rows: Vec<Vec<String>>, colors: &Colors) -> Div {
    let header = columns.iter().map(|(title, _)| title.to_string()).collect();
    div()
        .flex()
        .flex_col()
        .child(row(columns, header, colors).font_weight(FontWeight::SEMIBOLD))
        .children(rows.into_iter().map(|cells| row(columns, cells, colors)))
}

fn row(columns: &[Column], cells: Vec<String>, colors: &Colors) -> Div {
    div().flex().gap_3().py_1().border_b_1().border_color(colors.border).text_sm().children(cells.into_iter().zip(columns).map(|(text, (_, width))| {
        let cell = div().child(text);
        match width {
            Some(width) => cell.w(px(*width)).flex_none(),
            None => cell.flex_1().min_w_0(),
        }
    }))
}
