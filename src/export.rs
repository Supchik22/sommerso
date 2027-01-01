//! The window that asks what to export: the format, the size and whether every look goes out.

use super::*;
use chebrium::layout::{self, Node};

/// What the window changes in a frame.
struct Ask {
    e: Export,
    cancel: bool,
    go: bool,
}

/// What is chosen: the format, the size (`own`: that of the picture, when it is none of the usual ones) and the looks.
fn page<'a>(e: &Export, own: Option<u32>) -> Node<'a, Ask> {
    let title = layout::custom(0.0, 24.0, |ui: &mut Ui<'_>, r: [f32; 4], _: &mut Ask| ui.text(r[0], r[1] + 18.0, "Export", 18.0, true, ui.ink, 0.95, Align::Left));
    let formats = layout::pick(&Format::ALL.map(|f| (f, f.label())), |a: &mut Ask| &mut a.e.format);
    let about = e.format.about();
    let about = layout::custom(0.0, 16.0, move |ui: &mut Ui<'_>, r: [f32; 4], _: &mut Ask| ui.text(r[0], r[1] + 12.0, about, 12.5, false, ui.ink, 0.6, Align::Left));
    let size = if e.format.has_sizes() {
        layout::custom(0.0, 28.0, |ui: &mut Ui<'_>, r: [f32; 4], _: &mut Ask| ui.text(r[0] + r[2], r[1] + 19.0, "all, in one file", 13.0, false, ui.ink, 0.5, Align::Right))
    } else {
        let sizes: Vec<u32> = files::SIZES.iter().copied().chain(own).collect();
        let at = sizes.iter().position(|s| *s == e.size).unwrap_or(4);
        layout::custom(0.0, 28.0, move |ui: &mut Ui<'_>, r: [f32; 4], a: &mut Ask| {
            let names: Vec<String> = sizes.iter().map(u32::to_string).collect();
            let mut at = at;
            if ui.segmented(r, &names.iter().map(String::as_str).collect::<Vec<_>>(), &mut at) {
                a.e.size = sizes.get(at).copied().unwrap_or(1024);
            }
        })
    };
    let size = layout::row(vec![layout::label("Size").width(60.0), size.fill()]).gap(0.0);
    let looks = layout::switch_row("Every look, a file each", |a: &mut Ask| &mut a.e.all_looks).height(24.0);
    layout::column(vec![layout::column(vec![title, formats, about]).gap(12.0), size, looks]).gap(16.0)
}

fn buttons<'a>() -> Node<'a, Ask> {
    let cancel = layout::button("Cancel", |a: &mut Ask| a.cancel = true);
    let go = layout::custom(0.0, 32.0, |ui: &mut Ui<'_>, r: [f32; 4], a: &mut Ask| a.go = ui.button(r, "Export…", true));
    layout::row(vec![cancel.height(32.0).fill(), go.fill()]).gap(10.0)
}

impl Composer {
    pub(super) fn draw_export(&mut self, ui: &mut Ui<'_>, size: [f32; 2], host: &mut Host) {
        let [w, h] = size;
        ui.fill([0.0, 0.0, w, h], 0.0, page_color(ui), 1.0);
        // (a picture's own size too, when it is none of those)
        let own = self.doc.as_ref().map(files::own_size).filter(|s| !files::SIZES.contains(s));
        let was = self.export.format;
        let mut ask = Ask { e: self.export, cancel: false, go: false };
        page(&ask.e, own).show(ui, 24.0, 22.0, w - 48.0, &mut ask);
        buttons().show(ui, 24.0, h - 52.0, w - 48.0, &mut ask);
        self.export = ask.e;
        // (the line about the format and the sizes under it are of the one there was: draw again)
        if self.export.format != was {
            host.redraw = true;
        }
        if ask.cancel {
            host.quit = true;
        }
        if ask.go {
            self.ask_export();
        }
    }
}
