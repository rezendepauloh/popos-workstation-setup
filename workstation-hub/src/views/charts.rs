use crate::app::Message;
use cosmic::iced::alignment::{Horizontal, Vertical};
use cosmic::iced::widget::canvas::{self, Canvas, Frame, Geometry, LineCap, LineJoin, Path, Stroke, Text};
use cosmic::iced::{Alignment, Color, Length, Point, Radians, Rectangle, Size, mouse};
use cosmic::prelude::*;
use cosmic::widget;
use std::f32::consts::{FRAC_PI_2, TAU};

// Paleta semântica harmonizada com o COSMIC Desktop
pub const COLOR_CYAN: Color = Color::from_rgb(0.24, 0.78, 0.94);
pub const COLOR_PURPLE: Color = Color::from_rgb(0.58, 0.45, 0.98);
pub const COLOR_GREEN: Color = Color::from_rgb(0.28, 0.84, 0.52);
pub const COLOR_AMBER: Color = Color::from_rgb(0.96, 0.74, 0.25);
pub const COLOR_RED: Color = Color::from_rgb(0.94, 0.36, 0.40);
pub const COLOR_BLUE: Color = Color::from_rgb(0.32, 0.62, 0.98);
pub const COLOR_MUTED: Color = Color::from_rgb(0.55, 0.58, 0.64);

pub fn color_for_percent(pct: f32) -> Color {
    if pct >= 85.0 {
        COLOR_RED
    } else if pct >= 65.0 {
        COLOR_AMBER
    } else {
        COLOR_GREEN
    }
}

pub fn color_for_temp(temp_c: f32) -> Color {
    if temp_c >= 78.0 {
        COLOR_RED
    } else if temp_c >= 62.0 {
        COLOR_AMBER
    } else {
        COLOR_CYAN
    }
}

pub fn color_for_latency(ms: Option<f32>, online: bool) -> Color {
    if !online {
        return COLOR_RED;
    }
    match ms {
        Some(v) if v >= 60.0 => COLOR_RED,
        Some(v) if v >= 15.0 => COLOR_AMBER,
        Some(_) => COLOR_GREEN,
        None => COLOR_CYAN,
    }
}

pub fn format_rate_kib(kib_s: f32) -> String {
    if kib_s >= 1024.0 {
        format!("{:.2} MB/s", kib_s / 1024.0)
    } else if kib_s >= 1.0 {
        format!("{:.1} KB/s", kib_s)
    } else {
        format!("{:.0} B/s", (kib_s * 1024.0).max(0.0))
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = 1024.0 * 1024.0;
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
    let b = bytes as f64;
    if b >= GIB {
        format!("{:.2} GB", b / GIB)
    } else if b >= MIB {
        format!("{:.1} MB", b / MIB)
    } else if b >= KIB {
        format!("{:.0} KB", b / KIB)
    } else {
        format!("{bytes} B")
    }
}

fn track_color(theme: &cosmic::Theme) -> Color {
    if theme.cosmic().is_dark {
        Color::from_rgba(1.0, 1.0, 1.0, 0.10)
    } else {
        Color::from_rgba(0.0, 0.0, 0.0, 0.10)
    }
}

fn grid_color(theme: &cosmic::Theme) -> Color {
    if theme.cosmic().is_dark {
        Color::from_rgba(1.0, 1.0, 1.0, 0.08)
    } else {
        Color::from_rgba(0.0, 0.0, 0.0, 0.08)
    }
}

fn chart_bg_color(theme: &cosmic::Theme) -> Color {
    if theme.cosmic().is_dark {
        Color::from_rgba(0.0, 0.0, 0.0, 0.22)
    } else {
        Color::from_rgba(0.0, 0.0, 0.0, 0.04)
    }
}

fn text_color(theme: &cosmic::Theme) -> Color {
    if theme.cosmic().is_dark {
        Color::from_rgb(0.94, 0.95, 0.97)
    } else {
        Color::from_rgb(0.12, 0.14, 0.18)
    }
}

fn muted_text_color(theme: &cosmic::Theme) -> Color {
    let mut c = text_color(theme);
    c.a = 0.65;
    c
}

// ============================================================================
// 1. Gráfico de Área em Tempo Real (estilo COSMIC System Monitor)
// ============================================================================

struct AreaChartProgram {
    values: Vec<f32>,
    max_val: f32,
    color: Color,
    show_grid: bool,
    unit_label: Option<String>,
}

impl canvas::Program<Message, cosmic::Theme, cosmic::Renderer> for AreaChartProgram {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &cosmic::Renderer,
        theme: &cosmic::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let w = bounds.width;
        let h = bounds.height;
        if w < 4.0 || h < 4.0 {
            return vec![frame.into_geometry()];
        }

        // Fundo suave arredondado
        let bg = Path::rounded_rectangle(Point::ORIGIN, Size::new(w, h), 8.0.into());
        frame.fill(&bg, chart_bg_color(theme));

        let pad_x = 6.0;
        let pad_top = 8.0;
        let pad_bot = 6.0;
        let plot_w = (w - pad_x * 2.0).max(1.0);
        let plot_h = (h - pad_top - pad_bot).max(1.0);

        // Grade horizontal (25%, 50%, 75%)
        if self.show_grid {
            let g_col = grid_color(theme);
            for step in 1..=3 {
                let y = pad_top + plot_h * (step as f32 / 4.0);
                let line = Path::line(Point::new(pad_x, y), Point::new(w - pad_x, y));
                frame.stroke(&line, Stroke::default().with_color(g_col).with_width(1.0));
            }
        }

        let max_v = self.max_val.max(0.001);
        let n = self.values.len();

        if n >= 2 {
            let step_x = plot_w / (n - 1) as f32;
            let mut pts = Vec::with_capacity(n);
            for (i, &val) in self.values.iter().enumerate() {
                let x = pad_x + i as f32 * step_x;
                let ratio = (val / max_v).clamp(0.0, 1.0);
                let y = pad_top + plot_h * (1.0 - ratio);
                pts.push(Point::new(x, y));
            }

            // Preenchimento translúcido sob a curva
            let area = Path::new(|b| {
                b.move_to(Point::new(pts[0].x, pad_top + plot_h));
                for p in &pts {
                    b.line_to(*p);
                }
                if let Some(last) = pts.last() {
                    b.line_to(Point::new(last.x, pad_top + plot_h));
                }
                b.close();
            });
            let mut fill_col = self.color;
            fill_col.a = 0.22;
            frame.fill(&area, fill_col);

            // Linha principal
            let line = Path::new(|b| {
                b.move_to(pts[0]);
                for p in &pts[1..] {
                    b.line_to(*p);
                }
            });
            frame.stroke(
                &line,
                Stroke::default()
                    .with_color(self.color)
                    .with_width(2.0)
                    .with_line_join(LineJoin::Round)
                    .with_line_cap(LineCap::Round),
            );

            // Ponto de destaque no valor atual
            if let Some(&last) = pts.last() {
                let dot = Path::circle(last, 3.2);
                frame.fill(&dot, self.color);
            }
        } else if n == 1 {
            let ratio = (self.values[0] / max_v).clamp(0.0, 1.0);
            let y = pad_top + plot_h * (1.0 - ratio);
            let line = Path::line(Point::new(pad_x, y), Point::new(w - pad_x, y));
            frame.stroke(&line, Stroke::default().with_color(self.color).with_width(2.0));
        }

        // Etiqueta discreta de escala máxima no canto superior direito
        if let Some(ref unit) = self.unit_label {
            frame.fill_text(Text {
                content: unit.clone(),
                position: Point::new(w - pad_x - 2.0, pad_top),
                color: muted_text_color(theme),
                size: 10.0.into(),
                align_x: Horizontal::Right.into(),
                align_y: Vertical::Top,
                ..Text::default()
            });
        }

        vec![frame.into_geometry()]
    }
}

pub fn area_chart<'a>(
    values: Vec<f32>,
    max_val: f32,
    color: Color,
    height: f32,
    unit_label: Option<String>,
) -> Element<'a, Message> {
    Canvas::new(AreaChartProgram {
        values,
        max_val,
        color,
        show_grid: true,
        unit_label,
    })
    .width(Length::Fill)
    .height(Length::Fixed(height))
    .into()
}

pub fn sparkline<'a>(
    values: Vec<f32>,
    max_val: f32,
    color: Color,
    width: Length,
    height: f32,
) -> Element<'a, Message> {
    Canvas::new(AreaChartProgram {
        values,
        max_val,
        color,
        show_grid: false,
        unit_label: None,
    })
    .width(width)
    .height(Length::Fixed(height))
    .into()
}

// ============================================================================
// 2. Gráfico de Área Duplo (ex: Rede RX Download vs TX Upload)
// ============================================================================

struct DualAreaChartProgram {
    series_a: Vec<f32>,
    color_a: Color,
    series_b: Vec<f32>,
    color_b: Color,
    min_max_val: f32,
    top_label: Option<String>,
}

impl canvas::Program<Message, cosmic::Theme, cosmic::Renderer> for DualAreaChartProgram {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &cosmic::Renderer,
        theme: &cosmic::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let w = bounds.width;
        let h = bounds.height;
        if w < 4.0 || h < 4.0 {
            return vec![frame.into_geometry()];
        }

        let bg = Path::rounded_rectangle(Point::ORIGIN, Size::new(w, h), 8.0.into());
        frame.fill(&bg, chart_bg_color(theme));

        let pad_x = 6.0;
        let pad_top = 8.0;
        let pad_bot = 6.0;
        let plot_w = (w - pad_x * 2.0).max(1.0);
        let plot_h = (h - pad_top - pad_bot).max(1.0);

        let g_col = grid_color(theme);
        for step in 1..=3 {
            let y = pad_top + plot_h * (step as f32 / 4.0);
            let line = Path::line(Point::new(pad_x, y), Point::new(w - pad_x, y));
            frame.stroke(&line, Stroke::default().with_color(g_col).with_width(1.0));
        }

        let max_a = self.series_a.iter().copied().fold(0.0_f32, f32::max);
        let max_b = self.series_b.iter().copied().fold(0.0_f32, f32::max);
        let scale_max = max_a.max(max_b).max(self.min_max_val).max(1.0);

        let draw_series = |frame: &mut Frame, vals: &[f32], color: Color| {
            if vals.len() < 2 {
                return;
            }
            let step_x = plot_w / (vals.len() - 1) as f32;
            let pts: Vec<Point> = vals
                .iter()
                .enumerate()
                .map(|(i, &v)| {
                    let x = pad_x + i as f32 * step_x;
                    let ratio = (v / scale_max).clamp(0.0, 1.0);
                    let y = pad_top + plot_h * (1.0 - ratio);
                    Point::new(x, y)
                })
                .collect();

            let area = Path::new(|b| {
                b.move_to(Point::new(pts[0].x, pad_top + plot_h));
                for p in &pts {
                    b.line_to(*p);
                }
                if let Some(last) = pts.last() {
                    b.line_to(Point::new(last.x, pad_top + plot_h));
                }
                b.close();
            });
            let mut fill_col = color;
            fill_col.a = 0.16;
            frame.fill(&area, fill_col);

            let line = Path::new(|b| {
                b.move_to(pts[0]);
                for p in &pts[1..] {
                    b.line_to(*p);
                }
            });
            frame.stroke(
                &line,
                Stroke::default()
                    .with_color(color)
                    .with_width(2.0)
                    .with_line_join(LineJoin::Round)
                    .with_line_cap(LineCap::Round),
            );
        };

        draw_series(&mut frame, &self.series_a, self.color_a);
        draw_series(&mut frame, &self.series_b, self.color_b);

        if let Some(ref lbl) = self.top_label {
            frame.fill_text(Text {
                content: lbl.clone(),
                position: Point::new(w - pad_x - 2.0, pad_top),
                color: muted_text_color(theme),
                size: 10.0.into(),
                align_x: Horizontal::Right.into(),
                align_y: Vertical::Top,
                ..Text::default()
            });
        }

        vec![frame.into_geometry()]
    }
}

pub fn dual_area_chart<'a>(
    series_a: Vec<f32>,
    color_a: Color,
    series_b: Vec<f32>,
    color_b: Color,
    min_max_val: f32,
    height: f32,
    top_label: Option<String>,
) -> Element<'a, Message> {
    Canvas::new(DualAreaChartProgram {
        series_a,
        color_a,
        series_b,
        color_b,
        min_max_val,
        top_label,
    })
    .width(Length::Fill)
    .height(Length::Fixed(height))
    .into()
}

// ============================================================================
// 3. Medidor Circular (Donut Gauge)
// ============================================================================

struct DonutGaugeProgram {
    fraction: f32,
    color: Color,
    center_text: String,
    sub_text: String,
}

impl canvas::Program<Message, cosmic::Theme, cosmic::Renderer> for DonutGaugeProgram {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &cosmic::Renderer,
        theme: &cosmic::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let side = bounds.width.min(bounds.height);
        if side < 16.0 {
            return vec![frame.into_geometry()];
        }
        let center = Point::new(bounds.width / 2.0, bounds.height / 2.0);
        let stroke_w = (side * 0.11).clamp(5.0, 11.0);
        let radius = (side / 2.0) - stroke_w;

        // Trilha de fundo 360°
        let track = Path::circle(center, radius);
        frame.stroke(
            &track,
            Stroke::default()
                .with_color(track_color(theme))
                .with_width(stroke_w),
        );

        // Arco de progresso a partir de 12h (-PI/2)
        let frac = self.fraction.clamp(0.0, 1.0);
        if frac > 0.005 {
            let start = -FRAC_PI_2;
            let end = start + TAU * frac.min(0.999);
            let arc = Path::new(|b| {
                b.arc(canvas::path::Arc {
                    center,
                    radius,
                    start_angle: Radians(start),
                    end_angle: Radians(end),
                });
            });
            frame.stroke(
                &arc,
                Stroke::default()
                    .with_color(self.color)
                    .with_width(stroke_w)
                    .with_line_cap(LineCap::Round),
            );
        }

        // Texto central
        let main_size = (side * 0.21).clamp(11.0, 20.0);
        let sub_size = (side * 0.12).clamp(9.0, 12.0);
        let y_offset = if self.sub_text.is_empty() { 0.0 } else { -sub_size * 0.55 };

        frame.fill_text(Text {
            content: self.center_text.clone(),
            position: Point::new(center.x, center.y + y_offset),
            color: text_color(theme),
            size: main_size.into(),
            align_x: Horizontal::Center.into(),
            align_y: Vertical::Center,
            ..Text::default()
        });

        if !self.sub_text.is_empty() {
            frame.fill_text(Text {
                content: self.sub_text.clone(),
                position: Point::new(center.x, center.y + main_size * 0.62),
                color: muted_text_color(theme),
                size: sub_size.into(),
                align_x: Horizontal::Center.into(),
                align_y: Vertical::Center,
                ..Text::default()
            });
        }

        vec![frame.into_geometry()]
    }
}

pub fn donut_gauge<'a>(
    fraction: f32,
    color: Color,
    center_text: impl Into<String>,
    sub_text: impl Into<String>,
    size: f32,
) -> Element<'a, Message> {
    Canvas::new(DonutGaugeProgram {
        fraction,
        color,
        center_text: center_text.into(),
        sub_text: sub_text.into(),
    })
    .width(Length::Fixed(size))
    .height(Length::Fixed(size))
    .into()
}

// ============================================================================
// 4. Barra Horizontal Proporcional / Segmentada
// ============================================================================

struct SegmentedBarProgram {
    segments: Vec<(f32, Color)>,
}

impl canvas::Program<Message, cosmic::Theme, cosmic::Renderer> for SegmentedBarProgram {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &cosmic::Renderer,
        theme: &cosmic::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let w = bounds.width;
        let h = bounds.height;
        if w < 2.0 || h < 2.0 {
            return vec![frame.into_geometry()];
        }
        let r = (h / 2.0).min(6.0);

        let bg = Path::rounded_rectangle(Point::ORIGIN, Size::new(w, h), r.into());
        frame.fill(&bg, track_color(theme));

        let mut cursor_x = 0.0_f32;
        for &(frac, col) in &self.segments {
            let f = frac.clamp(0.0, 1.0);
            let seg_w = (w * f).min((w - cursor_x).max(0.0));
            if seg_w >= 1.5 {
                let seg = Path::rounded_rectangle(
                    Point::new(cursor_x, 0.0),
                    Size::new(seg_w, h),
                    r.into(),
                );
                frame.fill(&seg, col);
                cursor_x += seg_w;
            }
        }

        vec![frame.into_geometry()]
    }
}

pub fn usage_bar<'a>(fraction: f32, color: Color, height: f32) -> Element<'a, Message> {
    segmented_bar(vec![(fraction, color)], height)
}

pub fn segmented_bar<'a>(segments: Vec<(f32, Color)>, height: f32) -> Element<'a, Message> {
    Canvas::new(SegmentedBarProgram { segments })
        .width(Length::Fill)
        .height(Length::Fixed(height))
        .into()
}

// ============================================================================
// 5. Pílula de Status & Card de Métrica COSMIC
// ============================================================================

struct DotProgram {
    color: Color,
}

impl canvas::Program<Message, cosmic::Theme, cosmic::Renderer> for DotProgram {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &cosmic::Renderer,
        _theme: &cosmic::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let center = Point::new(bounds.width / 2.0, bounds.height / 2.0);
        let r = (bounds.width.min(bounds.height) / 2.0).max(2.0);
        frame.fill(&Path::circle(center, r), self.color);
        vec![frame.into_geometry()]
    }
}

pub fn status_dot<'a>(color: Color, size: f32) -> Element<'a, Message> {
    Canvas::new(DotProgram { color })
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .into()
}

pub fn status_pill<'a>(label: impl Into<String>, color: Color) -> Element<'a, Message> {
    let row = widget::row::with_capacity(2)
        .spacing(6)
        .align_y(Alignment::Center)
        .push(status_dot(color, 8.0))
        .push(widget::text::caption(label.into()));

    widget::container(row)
        .padding([4, 10])
        .class(cosmic::theme::Container::Card)
        .into()
}

pub fn metric_card<'a>(
    content: impl Into<Element<'a, Message>>,
    width: Length,
) -> Element<'a, Message> {
    widget::container(content)
        .padding(12)
        .width(width)
        .class(cosmic::theme::Container::Card)
        .into()
}
