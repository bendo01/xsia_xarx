use gpui::{AnyElement, Div, FontWeight, SharedString, colors::Colors, div, prelude::*, px};

/// A column title and its width; `None` takes the remaining space.
pub type Column = (SharedString, Option<f32>);

/// Width of the column that holds a row's button
const ACTION_WIDTH: f32 = 90.;

/// A header and rows with aligned columns.
pub fn table(columns: &[Column], rows: Vec<Vec<String>>, colors: &Colors) -> Div {
    table_with_actions(columns, rows.into_iter().map(|cells| (cells, None)).collect(), colors)
}

/// Like [`table`], with an optional button at the end of each row.
pub fn table_with_actions(columns: &[Column], rows: Vec<(Vec<String>, Option<AnyElement>)>, colors: &Colors) -> Div {
    table_with_action_width(columns, rows, ACTION_WIDTH, colors)
}

/// Like [`table_with_actions`], for rows with several buttons.
pub fn table_with_action_width(columns: &[Column], rows: Vec<(Vec<String>, Option<AnyElement>)>, width: f32, colors: &Colors) -> Div {
    let has_actions = rows.iter().any(|(_, action)| action.is_some());
    let header = columns.iter().map(|(title, _)| title.to_string()).collect();
    let slot = |action: Option<AnyElement>| div().w(px(width)).flex_none().children(action);
    div()
        .flex()
        .flex_col()
        .child(row(columns, header, colors).font_weight(FontWeight::SEMIBOLD).when(has_actions, |d| d.child(slot(None))))
        .children(rows.into_iter().map(|(cells, action)| row(columns, cells, colors).when(has_actions, |d| d.child(slot(action)))))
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
