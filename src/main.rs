use eframe::egui;
use egui_plot::{Line, Plot, PlotBounds, PlotPoint, PlotPoints, Points, Text};

struct QuadraticApp {
    a: f64,
    b: f64,
    c: f64,
    x_min: f64,
    x_max: f64,
    y_min: f64,
    y_max: f64,
    samples: usize,
    show_vertex: bool,
    show_roots: bool,
    show_origin: bool,
    show_axes: bool,
}

impl Default for QuadraticApp {
    fn default() -> Self {
        Self {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            x_min: -10.0,
            x_max: 10.0,
            y_min: -10.0,
            y_max: 10.0,
            samples: 400,
            show_vertex: true,
            show_roots: true,
            show_origin: true,
            show_axes: true,
        }
    }
}

impl QuadraticApp {
    fn sample(&self) -> PlotPoints {
        let n = self.samples.max(50);
        let dx = (self.x_max - self.x_min) / (n as f64 - 1.0);
        let mut pts = Vec::with_capacity(n);
        for i in 0..n {
            let x = self.x_min + dx * (i as f64);
            let y = self.a * x * x + self.b * x + self.c;
            pts.push([x, y]);
        }
        PlotPoints::from(pts)
    }
}

impl eframe::App for QuadraticApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("controls").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label("a:"); ui.add(egui::DragValue::new(&mut self.a).speed(0.1));
                ui.label("b:"); ui.add(egui::DragValue::new(&mut self.b).speed(0.1));
                ui.label("c:"); ui.add(egui::DragValue::new(&mut self.c).speed(0.1));
                ui.separator();
                ui.label("x_min:"); ui.add(egui::DragValue::new(&mut self.x_min).speed(0.5));
                ui.label("x_max:"); ui.add(egui::DragValue::new(&mut self.x_max).speed(0.5));
                ui.label("y_min:"); ui.add(egui::DragValue::new(&mut self.y_min).speed(0.5));
                ui.label("y_max:"); ui.add(egui::DragValue::new(&mut self.y_max).speed(0.5));
                ui.label("samples:"); ui.add(egui::DragValue::new(&mut self.samples).clamp_range(50..=5000));
                ui.separator();
                ui.checkbox(&mut self.show_axes, "axes");
                ui.checkbox(&mut self.show_vertex, "vertex");
                ui.checkbox(&mut self.show_roots, "roots");
                ui.checkbox(&mut self.show_origin, "O");
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            if self.x_max <= self.x_min || self.y_max <= self.y_min {
                ui.colored_label(egui::Color32::RED, "Invalid axis ranges");
                return;
            }

            let func_line = Line::new(self.sample())
                .color(egui::Color32::LIGHT_BLUE)
                .width(2.0);

            Plot::new("quadratic_plot")
                .allow_drag(true)
                .allow_scroll(true)
                .allow_boxed_zoom(true)
                .include_x(0.0)
                .include_y(0.0)
                .view_aspect(1.6)
                .show(ui, |plot_ui| {
                    // lock to user-specified bounds
                    plot_ui.set_plot_bounds(
                        PlotBounds::from_min_max([self.x_min, self.y_min], [self.x_max, self.y_max])
                    );

                    let bounds = plot_ui.plot_bounds();
                    let xmin = bounds.min()[0];
                    let xmax = bounds.max()[0];
                    let ymin_v = bounds.min()[1];
                    let ymax_v = bounds.max()[1];

                    if self.show_axes {
                        let h = Line::new(PlotPoints::from(vec![[xmin, 0.0], [xmax, 0.0]])).color(egui::Color32::GRAY);
                        let v = Line::new(PlotPoints::from(vec![[0.0, ymin_v], [0.0, ymax_v]])).color(egui::Color32::GRAY);
                        plot_ui.line(h); plot_ui.line(v);
                    }

                    plot_ui.line(func_line);

                    if self.show_vertex && self.a != 0.0 {
                        let xv = -self.b / (2.0 * self.a);
                        let yv = self.a * xv * xv + self.b * xv + self.c;
                        if xv >= xmin && xv <= xmax && yv >= ymin_v && yv <= ymax_v {
                            plot_ui.points(Points::new(PlotPoints::from(vec![[xv, yv]])).color(egui::Color32::YELLOW).radius(4.0));
                            plot_ui.text(Text::new(PlotPoint::new(xv, yv), "V").color(egui::Color32::YELLOW));
                        }
                    }

                    if self.show_roots && self.a != 0.0 {
                        let d = self.b * self.b - 4.0 * self.a * self.c;
                        if d >= 0.0 {
                            let s = d.sqrt();
                            let r1 = (-self.b + s) / (2.0 * self.a);
                            let r2 = (-self.b - s) / (2.0 * self.a);
                            let mut roots = Vec::new();
                            if r1 >= xmin && r1 <= xmax { roots.push([r1, 0.0]); }
                            if r2 >= xmin && r2 <= xmax && (r2 - r1).abs() > 1e-12 { roots.push([r2, 0.0]); }
                            if !roots.is_empty() {
                                plot_ui.points(Points::new(PlotPoints::from(roots)).color(egui::Color32::GREEN).radius(3.5));
                            }
                        }
                    }

                    if self.show_origin {
                        plot_ui.points(Points::new(PlotPoints::from(vec![[0.0, 0.0]])).color(egui::Color32::WHITE).radius(3.5));
                        plot_ui.text(Text::new(PlotPoint::new(0.0, 0.0), "O").color(egui::Color32::WHITE));
                    }
                });
        });
    }
}

fn main() -> eframe::Result<()> {
    let opts = eframe::NativeOptions::default();
    eframe::run_native("Quadratic Grapher", opts, Box::new(|_cc| Box::new(QuadraticApp::default())))
}