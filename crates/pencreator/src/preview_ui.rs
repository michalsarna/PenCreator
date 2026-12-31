//! The plot of the project: a window that shows what the pen will do, and the export of G-code.
use crate::plot::{self, MoveKind, Program};
use crate::App;
use base_ui::i18n::{tr, trf};
use base_ui::editor::EditorHost;
use base_ui::theme;
use eframe::egui::{self, Color32, Pos2, RichText, Stroke};

/// How the plot is looked at: the zoom and the shift on top of "fit to the window", and how much of it is drawn.
pub struct PlotView {
    pub zoom: f32,
    pub pan: egui::Vec2,
    /// From 0 to 1: how much of the program is shown.
    pub progress: f32,
    pub show_travel: bool,
    /// The sizes of the drawing over the paper, as on a technical drawing.
    pub show_dims: bool,
    /// Asked for by a button, done by the next picture (which knows the size of its window).
    pub fit: Option<Fit>,
}

/// What the view is fitted to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fit {
    /// The whole sheet.
    Area,
    /// The lines that are drawn.
    Elements,
}

impl Default for PlotView {
    fn default() -> PlotView {
        PlotView { zoom: 1.0, pan: egui::Vec2::ZERO, progress: 1.0, show_travel: true, show_dims: false, fit: None }
    }
}

impl PlotView {
    pub fn reset(&mut self) {
        self.zoom = 1.0;
        self.pan = egui::Vec2::ZERO;
    }
}

/// What the preview is drawn from, as it was when the preview was made (see `base_ui::preview_hold`).
pub(crate) struct Previewed {
    scene: base_core::scene::Scene,
    sel: Vec<u64>,
    layers: Vec<crate::layers::PenLayer>,
    pens: crate::pens::PenLibrary,
    device: crate::device::Device,
    two: Option<crate::sides::Sides>,
    rev: u64,
    one_by_one: bool,
    selection_only: bool,
    prog: Option<std::sync::Arc<Program>>,
    prog_rev: u64,
}

impl App {
    /// The project as it is now, for the preview.
    fn previewed(&self) -> Previewed {
        Previewed {
            scene: self.scene.clone(),
            sel: self.ed.sel.clone(),
            layers: self.layers.clone(),
            pens: self.pens.clone(),
            device: self.device.clone(),
            two: self.two.as_ref().map(|t| t.drawings()),
            rev: self.rev,
            one_by_one: self.one_by_one,
            selection_only: self.selection_only,
            prog: self.prog.clone(),
            prog_rev: self.prog_rev,
        }
    }

    /// Put what the preview was made from in the place of the project, to draw the preview; called again it puts the project back.
    fn swap_previewed(&mut self, s: &mut Previewed) {
        std::mem::swap(&mut self.scene, &mut s.scene);
        std::mem::swap(&mut self.ed.sel, &mut s.sel);
        std::mem::swap(&mut self.layers, &mut s.layers);
        std::mem::swap(&mut self.pens, &mut s.pens);
        std::mem::swap(&mut self.device, &mut s.device);
        std::mem::swap(&mut self.two, &mut s.two);
        std::mem::swap(&mut self.rev, &mut s.rev);
        std::mem::swap(&mut self.one_by_one, &mut s.one_by_one);
        std::mem::swap(&mut self.selection_only, &mut s.selection_only);
        std::mem::swap(&mut self.prog, &mut s.prog);
        std::mem::swap(&mut self.prog_rev, &mut s.prog_rev);
    }
}

impl App {
    /// The moves of the pen for the project as it is now: of what lies at least partly on the work area. What lies beside it is never
    /// drawn, nor shown in a preview, and a big drawing kept there does not make them slow.
    pub(crate) fn make_program(&self) -> Program {
        self.program_of(&self.job_scene().on_area(self.device.area.x, self.device.area.y))
    }

    /// The moves of the preview (the plot window and the toolpaths over the work area): those of the job.
    pub(crate) fn preview_program(&self) -> Program {
        self.make_program()
    }

    fn program_of(&self, scene: &base_core::scene::Scene) -> Program {
        let mut p = plot::generate_with(scene, &self.layers, &self.device, plot::JobOptions { one_by_one: self.one_by_one });
        // A two-sided drawing says at its head which side it is.
        if let Some(t) = &self.two {
            p.notes.insert(0, plot::Note { at: 0, text: base_ui::two_sided::side_comment(t.shown_b, t.flip), before_layer: true });
        }
        p
    }

    /// How many objects of the job lie wholly beside the work area (of both sides of a two-sided job) and how many reach beyond its
    /// edge, on layers that are drawn, and whether the job has two sides. The first are left out of the preview, the G-code and the
    /// machine.
    pub(crate) fn outside_objects(&self) -> (usize, usize, bool) {
        let made = |l: usize| self.layers.get(l).is_some_and(|l| l.enabled);
        let (w, h) = (self.device.area.x, self.device.area.y);
        if self.two.is_some() && !self.selection_only {
            let (a, b) = self.sides_scenes();
            let (a, b) = (a.outside_area(w, h, made), b.map_or((0, 0), |b| b.outside_area(w, h, made)));
            (a.0 + b.0, a.1 + b.1, true)
        } else {
            let (off, partly) = self.job_scene().outside_area(w, h, made);
            (off, partly, false)
        }
    }

    /// Tell the person what the job leaves out beside its work area (nothing when all of it is on it, or when they asked not to be
    /// told again for this project).
    pub(crate) fn note_outside(&self) {
        let (off, partly, several) = self.outside_objects();
        base_ui::area_note::tell_job(off, partly, several, &self.ed.outside_quiet);
    }

    /// What the job is made of: the whole drawing, or with "Selection only" the shapes that are selected now.
    pub(crate) fn job_scene(&self) -> std::borrow::Cow<'_, base_core::scene::Scene> {
        if self.selection_only {
            let (next_id, next_group) = self.scene.counters();
            let shapes = self.scene.shapes.iter().filter(|s| self.ed.sel.contains(&s.id)).cloned().collect();
            std::borrow::Cow::Owned(base_core::scene::Scene::from_parts(shapes, next_id, next_group))
        } else {
            std::borrow::Cow::Borrowed(&self.scene)
        }
    }

    /// Changes whenever the project or what the job makes of it changes: the key of the program that is kept.
    pub(crate) fn job_stamp(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (self.rev, self.one_by_one, self.selection_only).hash(&mut h);
        if self.selection_only {
            self.ed.sel.hash(&mut h);
        }
        h.finish()
    }

    /// Why there is nothing to draw: nothing is selected (with "Selection only"), or no shape is on a layer that is switched on.
    pub(crate) fn nothing_to_draw(&self) -> String {
        if self.selection_only && self.ed.sel.is_empty() {
            tr("There is nothing to draw: nothing is selected").to_string()
        } else {
            tr("There is nothing to draw: put shapes on layers that are switched on.").to_string()
        }
    }

    /// The program is made again when the project changed since it was made.
    pub(crate) fn refresh_program(&mut self) {
        if self.prog.is_none() || self.prog_rev != self.job_stamp() {
            self.prog = Some(std::sync::Arc::new(self.preview_program()));
            self.prog_rev = self.job_stamp();
        }
    }

    /// The toolpaths over the work area (the Toolpaths button): the lines in the colour of their layer, the moves with
    /// the pen up in light blue.
    pub(crate) fn paint_toolpaths(&mut self, v: &base_ui::editor::CanvasView) {
        if !self.toolpaths_on {
            return;
        }
        // Not made again while a shape is being dragged (a big job would be made at every frame of the drag): the old toolpaths
        // stay until the drag ends.
        if self.ed.drag.is_none() || self.prog.is_none() {
            self.refresh_program();
        }
        let Some(prog) = self.prog.as_ref() else { return };
        let h = self.device.area.y;
        let to_screen = |p: plot::P2| self.w2s(v.origin, base_core::geom::Pt::new(p[0], h - p[1]));
        // Moves that follow each other are one line, what is too small or out of sight is left out (`base_ui::lines`).
        // Only on the work area: the part of a path that reaches past its edge is cut off there.
        let bed = egui::Rect::from_two_pos(self.w2s(v.origin, base_core::geom::Pt::new(0.0, 0.0)), self.w2s(v.origin, base_core::geom::Pt::new(self.device.area.x, h)));
        let on_bed = v.painter.with_clip_rect(v.painter.clip_rect().intersect(bed.expand(1.0)));
        let mut lines = base_ui::lines::Lines::new(on_bed.clip_rect());
        let travel = Stroke::new(0.6, Color32::from_rgb(0x70, 0x90, 0xc0).gamma_multiply(0.8));
        for m in &prog.moves {
            match m.kind {
                MoveKind::Draw => {
                    let c = self.layers.get(m.layer).map_or(Color32::RED, |l| l.color32());
                    lines.add(to_screen(m.from), to_screen(m.to), Stroke::new(1.5, c), false);
                }
                MoveKind::Travel => lines.add(to_screen(m.from), to_screen(m.to), travel, false),
            }
        }
        lines.paint(&on_bed);
    }

    /// The camera view in the work area, in place of the drawing.
    pub(crate) fn camera_work_panel(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().id_salt("camera_work_area").auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::new().inner_margin(8).show(ui, |ui| self.camera_tab(ui));
        });
    }

    /// Open the plot window with a fresh program.
    pub(crate) fn open_preview(&mut self) {
        self.note_outside();
        self.prog = Some(std::sync::Arc::new(self.preview_program()));
        self.prog_rev = self.job_stamp();
        self.pv_hold.refresh();
        self.show_plot = true;
        self.panes.select(base_ui::work_panes::Content::Preview);
    }

    /// The G-code of the drawing as text (with the postprocessors), and the program it was made from. `None` (the reason is in the
    /// status line) when there is nothing to draw or a postprocessor failed.
    pub(crate) fn gcode_text(&mut self, name: &str) -> Option<(String, crate::plot::Program)> {
        if !self.gcode_variables_ok() {
            return None;
        }
        let prog = self.make_program();
        if prog.is_empty() {
            self.status = self.nothing_to_draw();
            return None;
        }
        let text = plot::to_gcode_info(&prog, &self.device, &self.layers, &self.pens, &self.gcode_info(name));
        let text = self.postprocessed(text)?;
        Some((text, prog))
    }

    /// What the variables of the own G-code are made of: the project, the machine and the moment (the box and the layer are filled
    /// in when the program is written).
    pub(crate) fn gcode_info(&self, name: &str) -> base_core::gcode_out::Info {
        base_core::gcode_out::Info { project_name: name.to_string(), project_path: self.path.as_ref().map(|p| p.display().to_string()).unwrap_or_default(), notes: self.description.clone(), ..base_core::gcode_out::Info::now() }
    }

    /// Are the variables in the own G-code of the device all known? When not, the reason goes to the status line and the file is
    /// not made.
    pub(crate) fn gcode_variables_ok(&mut self) -> bool {
        match self.device.check_variables() {
            Ok(()) => true,
            Err(e) => {
                self.status = trf("The own G-code of the device: {}", &[&e]);
                false
            }
        }
    }

    pub(crate) fn gcode_name(&self) -> String {
        self.path.as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "untitled".into())
    }

    /// Ask where to write the G-code and write it.
    pub(crate) fn export_gcode(&mut self) {
        if self.two.is_some() && !self.selection_only {
            // A two-sided drawing: asked first whether in one file or in two (`export_sides`).
            self.sides_save.ask_save();
            return;
        }
        let name = self.gcode_name();
        let Some((text, prog)) = self.gcode_text(&name) else { return };
        let Some(p) = rfd::FileDialog::new().add_filter("G-code", &["nc", "gcode", "ngc"]).set_file_name(format!("{name}.nc")).save_file() else { return };
        self.status = match std::fs::write(&p, &text) {
            Ok(()) => trf("Saved {}", &[&p.display()]),
            Err(e) => trf("Could not save: {}", &[&e]),
        };
        if let Some(n) = &self.post_note {
            self.status.push_str(&format!(" — {n}"));
        }
        if !prog.warnings.is_empty() {
            self.status.push_str(&format!(" ({})", prog.warnings.iter().map(|w| w.text()).collect::<Vec<_>>().join("; ")));
        }
        if self.ed.grid_prefs.gcode_preview_after_save && p.exists() {
            self.time_gcode_for_device();
            if let Err(e) = base_ui::gcode_view_ui::open(&mut self.gcode_view, p) {
                self.status = e;
            }
        }
    }

    /// The G-code of the project as text in a tab of its own (coloured, open to edits); nothing is written to the disk. A project has
    /// one such tab: when it is open already it is shown (and made again when nothing was changed by hand).
    pub(crate) fn preview_gcode(&mut self) {
        self.note_outside();
        if self.two.is_some() && !self.selection_only {
            // A two-sided job: asked first whether as one text or one for each side (`show_sides`).
            self.sides_save.ask_show();
            return;
        }
        // The name of the project goes into the G-code (as when it is exported); the name of the file is the tab's.
        let stem = self.gcode_name();
        let name = format!("{stem}.nc");
        let slot = self.slot;
        let Some((text, prog)) = self.gcode_text(&stem) else { return };
        match self.gcode_texts.iter_mut().find(|g| g.slot == slot) {
            Some(g) => {
                if !g.dirty() {
                    g.replace(text);
                }
                g.name = name;
                // The G-code made again opens at its first line.
                g.to_start();
                self.panes.select(base_ui::work_panes::Content::GcodeText(slot));
            }
            None => self.gcode_texts.push(base_ui::gcode_text_ui::GcodeText::new(slot, &name, text)),
        }
        let stamp = self.gcode_stamp();
        if let Some(g) = self.gcode_texts.iter_mut().find(|g| g.slot == slot && !g.dirty()) {
            g.stamp = stamp;
        }
        self.status = if prog.warnings.is_empty() { tr("The G-code is shown, nothing is saved").to_string() } else { format!("{} ({})", tr("The G-code is shown, nothing is saved"), prog.warnings.iter().map(|w| w.text()).collect::<Vec<_>>().join("; ")) };
    }

    pub(crate) fn preview_window(&mut self, _ctx: &egui::Context) {
        if !self.show_plot {
            self.pv_tab_seen = false;
            self.pv_tab_shown = false;
            return;
        }
        // The preview is a tab of the work area (drawn by `preview_work_panel`); it is shown the first time it opens. A window of its
        // own is the tab that the person took out (`work_panes`), never a second copy.
        if !self.pv_tab_seen {
            self.pv_tab_shown = true;
            self.cam_ws_shown = false;
        }
        self.pv_tab_seen = true;
    }

    /// The options, totals and the picture (the same in the window and in the tab).
    /// The side chosen in it, when another one than the shown was.
    pub(crate) fn preview_body(&mut self, ui: &mut egui::Ui) -> Option<bool> {
        let prog: &Program = self.prog.as_ref().expect("the program was made above");
        // A two-sided drawing: the preview is of one side, the same one as the work area shows (and the one that is drawn). The side
        // changes after the picture, so the program shown is never one of the other side.
        let side_b = self.two.as_ref().map(|t| t.shown_b);
        let mut want_b = side_b;
        ui.horizontal_wrapped(|ui| {
            if let Some(b) = want_b.as_mut() {
                ui.selectable_value(b, false, tr("Side A"));
                ui.selectable_value(b, true, tr("Side B"));
                ui.separator();
            }
            base_ui::widgets::toggle(ui, &mut self.view.show_travel, tr("Moves with the pen up"), "");
            base_ui::widgets::toggle(ui, &mut self.view.show_dims, tr("Dimensions"), tr("Show the sizes of the job as on a technical drawing"));
            ui.separator();
            base_ui::widgets::area_colour(ui, tr("Paper colour"), &mut self.ed.grid_prefs.preview_color, Color32::WHITE);
        });
        ui.horizontal(|ui| {
            self.playback.show(ui, &mut self.view.progress);
        });
        let secs = prog.estimate_seconds(&self.device, &self.layers);
        ui.label(RichText::new(trf("Time {} / {}", &[&base_ui::widgets::fmt_time(secs * self.view.progress as f64), &base_ui::widgets::fmt_time(secs)])).strong());
        ui.label(
            RichText::new(trf("Lines: {} m, moves with the pen up: {} m, pen lifts: {}, about {} min", &[&format!("{:.2}", prog.draw_length() / 1000.0), &format!("{:.2}", prog.travel_length() / 1000.0), &prog.lifts(), &format!("{:.1}", secs / 60.0)])).color(theme::text_dim()),
        );
        for w in &prog.warnings {
            ui.label(RichText::new(format!("• {}", w.text())).color(Color32::from_rgb(0xd0, 0x70, 0x20)));
        }
        if prog.is_empty() {
            ui.add_space(30.0);
            ui.label(RichText::new(tr("There is nothing to show yet: draw shapes and put them on layers that are switched on.")).color(theme::text_dim()));
        } else {
            let paper = self.ed.grid_prefs.preview_color.map_or(Color32::WHITE, |c| Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]));
            let (w, h) = (self.device.area.x, self.device.area.y);
            // The shapes that are drawn, in the coordinates of the plot (Y up from the bottom of the sheet).
            let on = self.scene.on_area(w, h);
            let drawn = on.shapes.iter().filter(|s| self.layers.get(s.layer).is_some_and(|l| l.enabled && l.visible));
            let parts = base_ui::dims::Features::of(drawn, &|p| base_core::geom::Pt::new(p.x, h - p.y));
            let shown = base_ui::editor::EditorHost::units(self);
            let live = self.live_pen().filter(|_| self.machine.job_active()).map(|(p, pen)| ([p.x, h - p.y], pen));
            let sheet = Sheet { back: base_ui::editor::EditorHost::workspace_fill(self), size: (w, h), fill: paper, parts: &parts, units: (shown, self.device.units), live };
            show_plot(ui, &mut self.view, prog, &self.layers, &self.pens, &sheet);
        }
        want_b.filter(|want| side_b != Some(*want))
    }

    /// The preview as a tab of the work area, in place of the drawing.
    pub(crate) fn preview_work_panel(&mut self, ui: &mut egui::Ui) {
        // The whole tab has the colour under the work area (of the theme, or the one of the view options), not the black of the window.
        let fill = base_ui::editor::EditorHost::workspace_fill(self);
        ui.painter().rect_filled(ui.max_rect(), 0.0, fill);
        // A click beside the preview (or in another window) stops the animation.
        if self.playback.playing && base_ui::playback::clicked_away(ui, ui.max_rect()) {
            self.playback.playing = false;
        }
        // Made when the tab is opened or gone to, not while the project changes: until then it is drawn from what it was made from.
        let stale = self.hold_preview(ui.ctx());
        self.pv_hold.title(ui, stale);
        let mut held = if stale { self.pv_hold.take() } else { None };
        if let Some(s) = held.as_mut() {
            self.swap_previewed(s);
        }
        let want = egui::Frame::new().inner_margin(egui::Margin { left: 8, right: 8, top: 0, bottom: 3 }).show(ui, |ui| self.preview_body(ui)).inner;
        if let Some(mut s) = held {
            self.swap_previewed(&mut s);
            self.pv_hold.give_back(s);
        }
        if let Some(want) = want {
            // The side chosen in the preview: shown in the work area too.
            self.show_side(want);
            self.pv_hold.refresh();
            ui.ctx().request_repaint();
        }
    }

    /// Make the preview when it is due; `true` when the project has changed since it was made.
    fn hold_preview(&mut self, ctx: &egui::Context) -> bool {
        if self.pv_hold.begin(ctx, self.slot) {
            self.refresh_program();
            self.pv_hold.keep(self.slot, self.job_stamp(), self.previewed());
        }
        let stamp = self.job_stamp();
        let stale = self.pv_hold.stale(stamp);
        // The toolpaths over the work area may have made the program of another moment in the meantime.
        if !stale && (self.prog.is_none() || self.prog_rev != stamp) {
            if let Some(s) = self.pv_hold.state() {
                (self.prog, self.prog_rev) = (s.prog.clone(), s.prog_rev);
            }
        }
        stale
    }

    /// Is the preview a tab of the work area (so that the bar of the tabs has one for it)?
    pub(crate) fn preview_work_tab(&self) -> bool {
        // The preview is a tab (or a window of its own that the person took the tab out into); it is not a floating window of the program.
        self.show_plot
    }

    /// The tab was closed with its cross.
    pub(crate) fn preview_close(&mut self) {
        self.show_plot = false;
        self.pv_tab_shown = false;
        self.playback.playing = false;
    }
}

/// The paper and the lines on it, with the pen at the end of what is shown.
/// The sheet of the preview: its size, its colour, and the shapes that are drawn on it (for the dimensions).
struct Sheet<'a> {
    size: (f64, f64),
    fill: Color32,
    /// Round the sheet: the colour under the work area of the editor.
    back: Color32,
    parts: &'a base_ui::dims::Features,
    /// The units of the program and those of the machine.
    units: (base_core::units::Units, base_core::units::Units),
    /// Where the pen of the plotter is while a job runs (Y up).
    live: Option<([f64; 2], base_ui::live_tool::ToolAt)>,
}

fn show_plot(ui: &mut egui::Ui, view: &mut PlotView, prog: &Program, layers: &[crate::layers::PenLayer], pens: &crate::pens::PenLibrary, sheet: &Sheet) {
    let (w, h) = sheet.size;
    let paper_fill = sheet.fill;
    let size = base_ui::window::fill_size(ui).max(egui::vec2(200.0, 200.0));
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
    if resp.double_clicked() {
        view.reset();
    }
    if resp.dragged() {
        view.pan += resp.drag_delta();
    }
    if resp.hovered() {
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll != 0.0 {
            view.zoom = (view.zoom * (1.0 + scroll * 0.002)).clamp(0.2, 50.0);
        }
    }
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, sheet.back);
    let fit = ((rect.width() - 40.0) / w as f32).min((rect.height() - 40.0) / h as f32).max(0.01);
    match view.fit.take() {
        Some(Fit::Area) => view.reset(),
        Some(Fit::Elements) => {
            if let Some([x0, y0, x1, y1]) = prog.bounds() {
                // The lines (and half the width of the thickest pen) fill the window; the middle of the box goes to the middle.
                let pad = layers.iter().map(|l| l.pen_width).fold(0.0, f64::max) / 2.0;
                let (bw, bh) = ((x1 - x0 + 2.0 * pad).max(0.5), (y1 - y0 + 2.0 * pad).max(0.5));
                let scale = ((rect.width() - 40.0) / bw as f32).min((rect.height() - 40.0) / bh as f32).max(0.01);
                view.zoom = (scale / fit).clamp(0.2, 50.0);
                let scale = fit * view.zoom;
                let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
                view.pan = egui::vec2(-((cx - w / 2.0) as f32) * scale, ((cy - h / 2.0) as f32) * scale);
            }
        }
        None => {}
    }
    let scale = fit * view.zoom;
    let origin = rect.center() + view.pan - egui::vec2(w as f32 * scale / 2.0, -(h as f32) * scale / 2.0);
    let at = |p: [f64; 2]| Pos2::new(origin.x + p[0] as f32 * scale, origin.y - p[1] as f32 * scale);
    let paper = egui::Rect::from_two_pos(at([0.0, 0.0]), at([w, h]));
    painter.rect_filled(paper, 0.0, paper_fill);
    painter.rect_stroke(paper, 0.0, Stroke::new(1.0, theme::border()), egui::StrokeKind::Outside);
    let total: f64 = prog.moves.iter().map(|m| m.length()).sum();
    let shown = total * view.progress as f64;
    let mut done = 0.0;
    let mut pen_at = None;
    let marks: Vec<crate::pens::Pen> = layers.iter().map(|l| crate::pens_ui::pen_of_layer(l, pens)).collect();
    let mut shapes = vec![];
    // Moves that follow each other are one line, what is too small or out of sight is left out (`base_ui::lines`). Nothing is drawn
    // beside the sheet: the part of a line that reaches past its edge is cut off there.
    let on_paper = painter.with_clip_rect(painter.clip_rect().intersect(paper.expand(1.0)));
    let mut lines = base_ui::lines::Lines::new(on_paper.clip_rect());
    let travel = Stroke::new(1.0, Color32::from_rgb(0x60, 0x90, 0xd0));
    // A drag knife: the moves are the path of its axis (grey); what the tip cuts is drawn for every cut done so far.
    let knife = !prog.knife_tips.is_empty();
    let mut cuts_done = 0usize;
    let mut cutting = false;
    for m in &prog.moves {
        let len = m.length();
        if done >= shown {
            break;
        }
        let t = if len > 0.0 { ((shown - done) / len).min(1.0) } else { 1.0 };
        let to = [m.from[0] + (m.to[0] - m.from[0]) * t, m.from[1] + (m.to[1] - m.from[1]) * t];
        done += len;
        pen_at = Some(to);
        match m.kind {
            MoveKind::Draw if knife => {
                cutting = true;
                lines.add(at(m.from), at(to), Stroke::new(1.0, Color32::from_gray(0xa0)), false);
            }
            MoveKind::Travel if knife && cutting => {
                cutting = false;
                cuts_done += 1;
                if view.show_travel {
                    lines.add(at(m.from), at(to), travel, true);
                }
            }
            MoveKind::Draw => {
                if let Some(pen) = marks.get(m.layer) {
                    let dir = (m.to[1] - m.from[1]).atan2(m.to[0] - m.from[0]);
                    let t = (pen.thickness(dir) as f32 * scale).max(1.0);
                    let (a, b) = (at(m.from), at(to));
                    // A plain stroke of a thin pen goes into the lines; dots and the round ends of a thick pen are drawn as marks.
                    if (b - a).length() >= 0.3 && !(pen.cap == crate::pens::Cap::Round && t > 2.0) {
                        lines.add(a, b, Stroke::new(t, pen.color32()), false);
                    } else {
                        crate::pens_ui::mark_shapes(a, b, dir, pen, scale, &mut shapes);
                    }
                } else {
                    lines.add(at(m.from), at(to), Stroke::new(1.0, Color32::BLACK), false);
                }
            }
            MoveKind::Travel if view.show_travel => lines.add(at(m.from), at(to), travel, true),
            MoveKind::Travel => {}
        }
    }
    lines.paint(&on_paper);
    on_paper.extend(shapes);
    if knife {
        if cutting || view.progress >= 0.999 {
            cuts_done += 1;
        }
        for (layer, tip) in prog.knife_tips.iter().take(cuts_done) {
            let colour = layers.get(*layer).map_or(Color32::BLACK, |l| l.color32());
            on_paper.add(egui::Shape::line(tip.iter().map(|p| at(*p)).collect(), Stroke::new(1.6, colour)));
        }
    }
    if let Some(p) = pen_at {
        painter.circle_stroke(at(p), 5.0, Stroke::new(1.5, Color32::from_rgb(0xd0, 0x30, 0x30)));
    }
    if let Some((p, pen)) = sheet.live {
        base_ui::live_tool::paint(&painter, at(p), pen);
    }
    if view.show_dims {
        let to = |p: base_core::geom::Pt| at([p.x, p.y]);
        let st = base_ui::dims::DimStyle::on(paper_fill).in_units(sheet.units.0, sheet.units.1);
        base_ui::dims::drawing(&painter, &to, sheet.parts, Some(base_core::geom::Pt::new(0.0, 0.0)), &st);
    }
    // The zoom bar of every picture, in the lower left corner: the same as the wheel and the double click.
    let zoom_about_middle = |view: &mut PlotView, f: f32| {
        let z = (view.zoom * f).clamp(0.2, 50.0);
        view.pan *= z / view.zoom;
        view.zoom = z;
    };
    // Its fourth button fits all the objects (the whole picture is the work area).
    match base_ui::zoom_bar::overlay_with(ui, rect, view.zoom, &tr("Scroll to zoom, drag to move, double click to see the whole picture"), true) {
        Some(base_ui::zoom_bar::ZoomCmd::FitObjects) => view.fit = Some(Fit::Elements),
        Some(base_ui::zoom_bar::ZoomCmd::In) => zoom_about_middle(view, base_ui::zoom_bar::STEP),
        Some(base_ui::zoom_bar::ZoomCmd::Out) => zoom_about_middle(view, 1.0 / base_ui::zoom_bar::STEP),
        Some(base_ui::zoom_bar::ZoomCmd::Whole) => view.fit = Some(Fit::Area),
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use crate::App;
    use base_core::geom::Xf;
    use base_core::scene::Kind;

    #[test]
    fn the_preview_never_holds_what_lies_beside_the_work_area() {
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        let (w, h) = (a.device.area.x, a.device.area.y);
        a.scene.add(0, Kind::Rect { w: 30.0, h: 30.0 }, Xf::translate(20.0, 20.0));
        a.touch_rev();
        let on = a.preview_program().moves.len();
        assert!(on > 0);
        // Beside the work area, right and below: neither in the preview nor in the G-code.
        a.scene.add(0, Kind::Rect { w: 30.0, h: 30.0 }, Xf::translate(w + 50.0, 20.0));
        a.scene.add(0, Kind::Rect { w: 30.0, h: 30.0 }, Xf::translate(20.0, h + 50.0));
        a.touch_rev();
        assert_eq!(a.preview_program().moves.len(), on);
        assert_eq!(a.make_program().moves.len(), on);
        base_ui::area_note::tell(0, 0, false);
        a.open_preview();
        assert!(a.show_plot);
        assert_eq!(a.prog.as_ref().unwrap().moves.len(), on);
        // The person is told what was left out, with the preview and with the G-code.
        assert_eq!(base_ui::area_note::shown(), Some(base_ui::area_note::Outside { count: 2, partly: 0, several: false }));
        base_ui::area_note::tell(0, 0, false);
        a.preview_gcode();
        assert_eq!(base_ui::area_note::shown().map(|o| o.count), Some(2));
        // Not again for this project in this session, when the person asked so; a new project is told again.
        base_ui::area_note::tell(0, 0, false);
        a.ed.outside_quiet.note = true;
        a.preview_gcode();
        assert_eq!(base_ui::area_note::shown(), None);
        a.new_design();
        assert_eq!(a.ed.outside_quiet, Default::default());
    }

    /// A click on the drawing beside the preview (or in another window) stops the animation; a click on the preview does not.
    #[test]
    fn a_click_beside_the_preview_stops_its_animation() {
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        a.scene.add(0, Kind::Rect { w: 30.0, h: 30.0 }, Xf::translate(20.0, 20.0));
        a.open_preview();
        let mut t = 0.0;
        let mut frame = |a: &mut App, events: Vec<egui::Event>| {
            t += 0.05;
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 700.0));
            let mut out = ctx.run_ui(egui::RawInput { events, time: Some(t), screen_rect: Some(screen), ..Default::default() }, |ui| {
                a.preview_window(ui.ctx());
                egui::Panel::left("drawing").exact_size(400.0).resizable(false).show(ui, |ui| { ui.allocate_space(ui.available_size()); });
                egui::CentralPanel::no_frame().show(ui, |ui| a.preview_work_panel(ui));
            });
            out.textures_delta.clear();
        };
        let click = |x: f32| {
            let pos = egui::pos2(x, 690.0);
            vec![egui::Event::PointerMoved(pos), egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() }, egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() }]
        };
        frame(&mut a, vec![]);
        a.playback.playing = true;
        a.view.progress = 0.0;
        frame(&mut a, click(900.0));
        assert!(a.playback.playing, "a click on the preview leaves it playing");
        frame(&mut a, click(100.0));
        assert!(!a.playback.playing, "a click on the drawing stops it");
        a.playback.playing = true;
        a.view.progress = 0.0;
        frame(&mut a, vec![egui::Event::WindowFocused(false)]);
        assert!(!a.playback.playing, "a click in another window stops it");
    }

    #[test]
    fn the_preview_is_made_again_when_it_is_asked_for_and_is_drawn() {
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        a.open_preview();
        assert!(a.show_plot && a.prog.as_ref().unwrap().is_empty());
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            a.preview_window(ui.ctx());
            egui::CentralPanel::no_frame().show(ui, |ui| a.preview_work_panel(ui));
        });
        out.textures_delta.clear();
        a.scene.add(0, Kind::Rect { w: 30.0, h: 30.0 }, Xf::translate(20.0, 20.0));
        a.touch_rev();
        for asked in [false, true] {
            if asked {
                a.pv_hold.refresh();
            }
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                a.preview_window(ui.ctx());
                egui::CentralPanel::no_frame().show(ui, |ui| a.preview_work_panel(ui));
            });
            out.textures_delta.clear();
            assert_eq!(!a.prog.as_ref().unwrap().is_empty(), asked, "the new shape is drawn once it is asked for");
        }
        assert_eq!(a.prog_rev, a.job_stamp());
        a.view.progress = 0.4;
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            a.preview_window(ui.ctx());
            egui::CentralPanel::no_frame().show(ui, |ui| a.preview_work_panel(ui));
        });
        out.textures_delta.clear();
        // The two fits: the whole sheet is the first view; the lines of a small shape zoom in.
        let mut zoom_of = |fit| {
            a.view.fit = Some(fit);
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            a.preview_window(ui.ctx());
            egui::CentralPanel::no_frame().show(ui, |ui| a.preview_work_panel(ui));
        });
            out.textures_delta.clear();
            assert!(a.view.fit.is_none(), "the request is done by the picture");
            a.view.zoom
        };
        assert_eq!(zoom_of(super::Fit::Area), 1.0);
        assert!(zoom_of(super::Fit::Elements) > 1.5);
    }

    /// The preview in a pane beside the drawing: the changes of the drawing make no preview; a click on its button goes to the tab and
    /// makes it, and the next one closes it.
    #[test]
    fn a_preview_beside_the_drawing_waits_until_it_is_gone_to_and_its_button_brings_it_to_the_front_first() {
        use base_ui::work_panes::Content;
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        a.new_design();
        a.toolpaths_on = false;
        let doc = Content::Doc(a.slot);
        let frame = |a: &mut App| {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                a.preview_window(ui.ctx());
                egui::CentralPanel::no_frame().show(ui, |ui| a.central_panes(ui));
            });
            out.textures_delta.clear();
        };
        let moves = |a: &App| a.pv_hold.state().unwrap().prog.as_ref().unwrap().moves.len();
        a.toggle_preview(&ctx);
        frame(&mut a);
        a.panes.move_to(Content::Preview, 1, None);
        a.panes.select(doc);
        frame(&mut a);
        assert_eq!(moves(&a), 0);
        a.scene.add(0, Kind::Rect { w: 30.0, h: 30.0 }, Xf::translate(20.0, 20.0));
        a.touch_rev();
        for _ in 0..3 {
            frame(&mut a);
        }
        assert!(moves(&a) == 0 && a.pv_hold.stale(a.job_stamp()), "not while the drawing is worked on");
        assert_eq!(a.scene.shapes.len(), 1, "the drawing is back in its place");
        a.toggle_preview(&ctx);
        frame(&mut a);
        assert!(a.show_plot && moves(&a) > 0 && !a.pv_hold.stale(a.job_stamp()), "gone to: made now");
        a.toggle_preview(&ctx);
        frame(&mut a);
        assert!(!a.show_plot, "it was in use: closed");
        // As a tab behind the drawing: to the front first.
        a.toggle_preview(&ctx);
        frame(&mut a);
        a.panes.select(doc);
        frame(&mut a);
        a.toggle_preview(&ctx);
        assert!(a.show_plot && a.panes.panes[a.panes.focus].shown() == Some(Content::Preview));
        a.toggle_preview(&ctx);
        assert!(!a.show_plot);
    }

    /// Both frames go round the program of the job: what lies beside the work area is not in it.
    #[test]
    fn the_box_of_the_job_leaves_out_what_lies_beside_the_work_area() {
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        a.new_design();
        a.scene.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(20.0, 20.0));
        let on = a.make_program().bounds().expect("drawn");
        a.scene.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(a.device.area.x + 50.0, 20.0));
        assert_eq!(a.make_program().bounds(), Some(on));
    }

    #[test]
    fn the_preview_is_always_a_tab_of_the_work_area_and_draws_there() {
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        assert!(!a.preview_work_tab(), "closed to begin with");
        a.open_preview();
        assert!(a.preview_work_tab(), "a tab, not a floating window");
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            a.preview_window(ui.ctx());
            egui::CentralPanel::no_frame().show(ui, |ui| a.preview_work_panel(ui));
        });
        out.textures_delta.clear();
        a.preview_close();
        assert!(!a.preview_work_tab() && !a.show_plot);
    }

    #[test]
    fn the_tab_opens_shown_again_after_it_was_closed_and_the_camera_tab_gives_way() {
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        a.open_preview();
        a.cam_ws_shown = true;
        a.preview_close();
        assert!(!a.show_plot && !a.pv_tab_shown);
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            a.preview_window(ui.ctx());
            egui::CentralPanel::no_frame().show(ui, |ui| a.preview_work_panel(ui));
        });
        out.textures_delta.clear();
        // Opened again: it is still a tab, and the shown one.
        a.open_preview();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            a.preview_window(ui.ctx());
            egui::CentralPanel::no_frame().show(ui, |ui| a.preview_work_panel(ui));
        });
        out.textures_delta.clear();
        assert!(a.preview_work_tab() && a.pv_tab_shown && !a.cam_ws_shown);
    }

    #[test]
    fn the_paper_is_white_until_a_colour_is_chosen_in_the_bar() {
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        a.scene.add(0, Kind::Rect { w: 30.0, h: 30.0 }, Xf::translate(20.0, 20.0));
        a.touch_rev();
        a.open_preview();
        let fills = |a: &mut App| {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                a.preview_window(ui.ctx());
                egui::CentralPanel::no_frame().show(ui, |ui| a.preview_work_panel(ui));
            });
            out.textures_delta.clear();
            let label = out.shapes.iter().any(|s| matches!(&s.shape, egui::epaint::Shape::Text(t) if t.galley.text() == "Paper colour"));
            assert!(label, "the colour is in the bar of the preview");
            out.shapes.iter().filter_map(|s| if let egui::epaint::Shape::Rect(r) = &s.shape { Some(r.fill) } else { None }).collect::<Vec<_>>()
        };
        assert!(fills(&mut a).contains(&egui::Color32::WHITE));
        a.ed.grid_prefs.preview_color = Some([0xf0, 0xe0, 0xc0, 0xff]);
        assert!(fills(&mut a).contains(&egui::Color32::from_rgb(0xf0, 0xe0, 0xc0)));
    }
}
