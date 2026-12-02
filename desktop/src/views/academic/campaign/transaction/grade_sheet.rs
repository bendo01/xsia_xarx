//! Grading one class: a mark per student and component, the final mark and grade previewed as they are typed, saving,
//! and finalising. Mirrors `web_app/src/routes/lecturer/academic/campaign/transaction/teach/[id]/grade.tsx`; the server
//! computes what is stored.

use crate::controllers::AppController;
use crate::controllers::academic::campaign::transaction::grade_sheet::{GradeController, GradeState};
use crate::dtos::academic::campaign::transaction::grade_sheet::{ComponentMark, Grade, GradeSheet, RowInput, SheetRow, mark_text, parse_mark};
use crate::library::i18n::{Lang, Msg};
use crate::views::components::widgets::{button, note};
use gpui::{AnyElement, AppContext, Context, Div, Entity, FontWeight, Subscription, Window, colors::Colors, div, prelude::*, px, rgb_to_hsla};
use gpui_ce_elements::editable_text::{EditableTextState, StringStorage, text_input};
use std::collections::HashMap;

const CODE_WIDTH: f32 = 110.;
const MARK_WIDTH: f32 = 80.;
const FINAL_WIDTH: f32 = 90.;
const GRADE_WIDTH: f32 = 70.;

/// What has been typed in one row
struct Typed {
    /// By component id; `None` where the text is not a mark
    marks: Vec<(String, Option<f64>)>,
}

impl Typed {
    fn valid(&self) -> bool {
        self.marks.iter().all(|(_, m)| m.is_some())
    }

    fn values(&self) -> HashMap<String, f64> {
        self.marks.iter().map(|(id, m)| (id.clone(), m.unwrap_or(0.0))).collect()
    }

    /// Differs from what the server holds
    fn changed(&self, row: &SheetRow) -> bool {
        self.marks.iter().any(|(id, m)| m.is_none_or(|m| (m - row.mark_of(id)).abs() > 1e-9))
    }
}

pub struct GradeSheetView {
    app: Entity<AppController>,
    controller: Entity<GradeController>,
    /// One input per row and component, in sheet order; empty for final rows
    inputs: Vec<Vec<Entity<EditableTextState>>>,
    /// The sheet generation the inputs were made for
    filled: u64,
    input_subs: Vec<Subscription>,
    _subs: [Subscription; 2],
}

impl GradeSheetView {
    pub fn new(app: Entity<AppController>, teach_id: String, cx: &mut Context<Self>) -> Self {
        let controller = cx.new(|_| GradeController::new(app.clone(), teach_id));
        let subs = [
            cx.observe(&app, |_, _, cx| cx.notify()),
            cx.observe(&controller, |this, _, cx| {
                this.refill(cx);
                cx.notify();
            }),
        ];
        controller.update(cx, |c, cx| c.load(cx));
        Self { app, controller, inputs: Vec::new(), filled: 0, input_subs: Vec::new(), _subs: subs }
    }

    /// New inputs holding the server's marks, whenever a new sheet arrives
    fn refill(&mut self, cx: &mut Context<Self>) {
        let state = self.controller.read(cx).state.clone();
        if state.generation == self.filled {
            return;
        }
        self.filled = state.generation;
        self.inputs.clear();
        self.input_subs.clear();
        let Some(sheet) = state.sheet else { return };
        for row in &sheet.rows {
            let mut cells = Vec::new();
            if !row.is_lock && !sheet.class_locked {
                for evaluation in &sheet.evaluations {
                    let text = mark_text(row.mark_of(&evaluation.id));
                    let input = cx.new(|cx| EditableTextState::new(StringStorage::from(text), cx));
                    self.input_subs.push(cx.observe(&input, |_, _, cx| cx.notify()));
                    cells.push(input);
                }
            }
            self.inputs.push(cells);
        }
    }

    fn typed(&self, row: usize, sheet: &GradeSheet, cx: &Context<Self>) -> Option<Typed> {
        let cells = self.inputs.get(row).filter(|c| !c.is_empty())?;
        let marks = sheet.evaluations.iter().zip(cells).map(|(e, input)| (e.id.clone(), parse_mark(input.read(cx).as_str()))).collect();
        Some(Typed { marks })
    }

    /// The rows to send: every editable row whose marks changed
    fn changes(&self, sheet: &GradeSheet, cx: &Context<Self>) -> (Vec<RowInput>, bool) {
        let mut rows = Vec::new();
        let mut valid = true;
        for (i, row) in sheet.rows.iter().enumerate() {
            let Some(typed) = self.typed(i, sheet, cx) else { continue };
            valid &= typed.valid();
            if typed.changed(row) {
                let marks = typed.marks.iter().map(|(id, m)| ComponentMark { evaluation_id: id.clone(), mark: m.unwrap_or(0.0) }).collect();
                rows.push(RowInput { detail_activity_id: row.detail_activity_id.clone(), marks });
            }
        }
        (rows, valid)
    }

    fn heading(&self, sheet: &GradeSheet, lang: Lang, colors: &Colors) -> Div {
        let title = [sheet.course_code.as_deref(), sheet.course_name.as_deref()].into_iter().flatten().collect::<Vec<_>>().join(" · ");
        let details = [
            sheet.academic_year.clone(),
            sheet.teach_name.clone(),
            sheet.course_credit.map(|c| format!("{} {}", mark_text(c), Msg::Credits.text(lang))),
        ]
        .into_iter()
        .flatten()
        .filter(|d| !d.trim().is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
        let components = sheet
            .evaluations
            .iter()
            .map(|e| format!("{} {}%", e.name, mark_text(e.weight)))
            .chain(std::iter::once(format!("{}: {}%", Msg::TotalWeight.text(lang), mark_text(sheet.total_weight))))
            .collect::<Vec<_>>()
            .join(" · ");
        div()
            .flex()
            .flex_col()
            .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).child(if title.is_empty() { Msg::GradeSheet.text(lang).to_owned() } else { title }))
            .child(note(details, colors))
            .when(!sheet.evaluations.is_empty(), |d| d.child(note(components, colors)))
    }

    fn grid(&self, sheet: &GradeSheet, lang: Lang, colors: &Colors, cx: &Context<Self>) -> Div {
        let cell = |width: Option<f32>, child: AnyElement| {
            let d = div().child(child);
            match width {
                Some(w) => d.w(px(w)).flex_none(),
                None => d.flex_1().min_w_0(),
            }
        };
        let text = |t: String| div().child(t).into_any_element();
        let line = || div().flex().items_center().gap_2().py_1().border_b_1().border_color(colors.border).text_sm();

        let mut header = line()
            .font_weight(FontWeight::SEMIBOLD)
            .child(cell(Some(CODE_WIDTH), text(Msg::StudentNumber.text(lang).to_owned())))
            .child(cell(None, text(Msg::FullName.text(lang).to_owned())));
        for evaluation in &sheet.evaluations {
            header = header.child(cell(Some(MARK_WIDTH), text(format!("{} ({}%)", evaluation.name, mark_text(evaluation.weight)))));
        }
        header = header
            .child(cell(Some(FINAL_WIDTH), text(Msg::FinalMark.text(lang).to_owned())))
            .child(cell(Some(GRADE_WIDTH), text(Msg::Grade.text(lang).to_owned())));

        let rows = sheet.rows.iter().enumerate().map(|(i, row)| {
            let typed = self.typed(i, sheet, cx);
            let (mark, grade): (f64, Option<&Grade>) = match &typed {
                Some(typed) => {
                    let mark = sheet.preview_mark(&typed.values());
                    (mark, sheet.preview_grade(mark).filter(|_| mark > 0.0))
                }
                None => (row.mark, sheet.grade(row.grade_id.as_deref())),
            };
            let mut line = line()
                .child(cell(Some(CODE_WIDTH), text(row.student_code.clone().unwrap_or_else(|| "-".to_owned()))))
                .child(cell(None, text(row.student_name.clone().unwrap_or_else(|| "-".to_owned()))));
            for (j, evaluation) in sheet.evaluations.iter().enumerate() {
                let content = match self.inputs.get(i).and_then(|c| c.get(j)) {
                    Some(input) => {
                        let valid = parse_mark(input.read(cx).as_str()).is_some();
                        text_input(("mark", i * 1000 + j))
                            .state(input.downgrade())
                            .caret_color(rgb_to_hsla(colors.text))
                            .caret_blink_interval_500ms()
                            .w(px(MARK_WIDTH - 8.))
                            .min_h_auto()
                            .max_h_auto()
                            .whitespace_nowrap()
                            .px_2()
                            .rounded_md()
                            .border_1()
                            .border_color(if valid { rgb_to_hsla(colors.border) } else { gpui::red() })
                            .bg(colors.container)
                            .into_any_element()
                    }
                    None => text(mark_text(row.mark_of(&evaluation.id))),
                };
                line = line.child(cell(Some(MARK_WIDTH), content));
            }
            let letter = grade.map_or_else(|| "-".to_owned(), |g| g.letter().to_owned());
            let letter = if row.is_lock { format!("{letter} · {}", Msg::Final.text(lang)) } else { letter };
            line.child(cell(Some(FINAL_WIDTH), text(mark_text(mark)))).child(cell(Some(GRADE_WIDTH), text(letter)))
        });
        div().flex().flex_col().child(header).children(rows)
    }

    fn actions(&self, sheet: &GradeSheet, state: &GradeState, lang: Lang, colors: &Colors, cx: &mut Context<Self>) -> Div {
        let (rows, valid) = self.changes(sheet, cx);
        let editable = !sheet.class_locked && !sheet.finalised();
        let can_save = editable && !state.busy && valid && !rows.is_empty();
        let can_finalise = editable && !state.busy && valid && rows.is_empty() && sheet.weights_valid() && !sheet.evaluations.is_empty();
        let save = button("grade-save", Msg::SaveMarks.text(lang), can_save, colors).when(can_save, |d| {
            d.on_click(cx.listener(move |this, _, _, cx| {
                let rows = rows.clone();
                this.controller.update(cx, |c, cx| c.save(rows, cx));
            }))
        });
        let label = if state.confirm_finalise { Msg::ConfirmFinalise } else { Msg::Finalise };
        let finalise = button("grade-finalise", label.text(lang), can_finalise, colors)
            .when(state.confirm_finalise, |d| d.text_color(gpui::red()))
            .when(can_finalise, |d| d.on_click(cx.listener(|this, _, _, cx| this.controller.update(cx, |c, cx| c.finalise(cx)))));

        let mut notes = Vec::new();
        if sheet.class_locked {
            notes.push(Msg::ClassLockedByProgram.text(lang).to_owned());
        } else if sheet.finalised() {
            notes.push(Msg::GradesFinal.text(lang).to_owned());
        }
        if !valid {
            notes.push(Msg::InvalidMarks.text(lang).to_owned());
        } else if editable && !self.changes(sheet, cx).0.is_empty() {
            notes.push(Msg::UnsavedMarks.text(lang).to_owned());
        }
        if editable && !sheet.evaluations.is_empty() && !sheet.weights_valid() {
            notes.push(Msg::WeightsMustBe100.text(lang).to_owned());
        }
        if let Some((saved, refused)) = state.saved {
            notes.push(format!("{saved} {} · {refused} {}", Msg::SavedRows.text(lang), Msg::RefusedRows.text(lang)));
        }
        div()
            .flex()
            .items_center()
            .gap_3()
            .child(div().flex_1().flex().flex_col().children(notes.into_iter().map(|n| note(n, colors))))
            .when(editable, |d| d.child(save).child(finalise))
    }
}

impl Render for GradeSheetView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = Colors::for_appearance(window);
        let lang = self.app.read(cx).lang;
        let state = self.controller.read(cx).state.clone();
        let panel = div().id("grade-sheet").size_full().overflow_y_scroll().flex().flex_col().gap_3();

        let failure = state.failure_text(lang).map(|t| div().text_sm().text_color(gpui::red()).child(t));
        let Some(sheet) = state.sheet.clone() else {
            let panel = panel.children(failure);
            return if state.loading {
                panel.child(note(Msg::Loading.text(lang), &colors))
            } else {
                panel.child(
                    button("grade-retry", Msg::Retry.text(lang), !state.busy, &colors)
                        .on_click(cx.listener(|this, _, _, cx| this.controller.update(cx, |c, cx| c.load(cx)))),
                )
            };
        };
        let panel = panel.child(self.heading(&sheet, lang, &colors)).children(failure);
        if sheet.evaluations.is_empty() && !sheet.class_locked {
            let can = !state.busy;
            return panel.child(note(Msg::NoComponents.text(lang), &colors)).child(
                button("grade-seed", Msg::CreateComponents.text(lang), can, &colors)
                    .when(can, |d| d.on_click(cx.listener(|this, _, _, cx| this.controller.update(cx, |c, cx| c.seed(cx))))),
            );
        }
        if sheet.rows.is_empty() {
            return panel.child(note(Msg::NoStudentsInClass.text(lang), &colors));
        }
        let actions = self.actions(&sheet, &state, lang, &colors, cx);
        panel.child(actions).child(self.grid(&sheet, lang, &colors, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_changes_only_when_a_mark_differs() {
        let row: SheetRow = serde_json::from_str(r#"{"detail_activity_id":"d1","marks":[{"evaluation_id":"e1","mark":80.0}]}"#).unwrap();
        let typed = |m: Option<f64>| Typed { marks: vec![("e1".to_owned(), m), ("e2".to_owned(), Some(0.0))] };
        assert!(!typed(Some(80.0)).changed(&row), "a missing stored mark reads 0");
        assert!(typed(Some(81.0)).changed(&row));
        assert!(typed(None).changed(&row) && !typed(None).valid());
        assert_eq!(typed(Some(80.0)).values()["e1"], 80.0);
    }
}
