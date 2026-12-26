use egui::{pos2, vec2, Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke};

pub fn draw_waveform(
    painter: &Painter,
    rect: Rect,
    time_sec: f64,
    active: bool,
    compact: bool,
    color: Color32,
) {
    let bars: &[f32] = if compact {
        &[0.42, 0.92, 0.60, 1.0, 0.50]
    } else {
        &[0.36, 0.86, 0.55, 1.0, 0.72, 0.46]
    };
    let bar_w = if compact { 2.1 } else { 2.6 };
    let gap = if compact { 2.0 } else { 2.4 };
    let total_w = bars.len() as f32 * bar_w + (bars.len() - 1) as f32 * gap;
    let start_x = rect.center().x - total_w * 0.5;
    let max_h = rect.height();
    let fill = if active {
        color
    } else {
        Color32::from_white_alpha(72)
    };

    for (i, peak) in bars.iter().enumerate() {
        let h = if active {
            let phase = (time_sec as f32) * (5.2 + i as f32 * 0.65) + i as f32 * 1.15;
            let wave = (phase.sin() * 0.5 + 0.5) * 0.72 + ((phase * 1.7).cos() * 0.5 + 0.5) * 0.28;
            (max_h * (0.22 + 0.78 * peak * wave)).max(3.0)
        } else {
            3.0
        };
        let x = start_x + i as f32 * (bar_w + gap);
        let y = rect.center().y - h * 0.5;
        let bar_rect = Rect::from_min_size(pos2(x, y), vec2(bar_w, h));
        painter.rect_filled(bar_rect, CornerRadius::same(2), fill);
    }
}

pub fn draw_play(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.5;
    let pts = vec![
        pos2(center.x - r * 0.62 + 1.0, center.y - r * 0.88),
        pos2(center.x + r * 0.92 + 1.0, center.y),
        pos2(center.x - r * 0.62 + 1.0, center.y + r * 0.88),
    ];
    painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
}

pub fn draw_pause(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let w = size * 0.28;
    let h = size * 0.86;
    let gap = size * 0.18;
    let left = Rect::from_center_size(pos2(center.x - gap * 0.5 - w * 0.5, center.y), vec2(w, h));
    let right = Rect::from_center_size(pos2(center.x + gap * 0.5 + w * 0.5, center.y), vec2(w, h));
    painter.rect_filled(left, CornerRadius::same(2), color);
    painter.rect_filled(right, CornerRadius::same(2), color);
}

pub fn draw_skip_back(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.45;
    let bar = Rect::from_center_size(pos2(center.x - r * 0.82, center.y), vec2(2.2, r * 1.55));
    painter.rect_filled(bar, CornerRadius::same(1), color);
    let pts = vec![
        pos2(center.x - r * 0.55, center.y),
        pos2(center.x + r * 0.85, center.y - r * 0.82),
        pos2(center.x + r * 0.85, center.y + r * 0.82),
    ];
    painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
}

pub fn draw_skip_forward(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.45;
    let bar = Rect::from_center_size(pos2(center.x + r * 0.82, center.y), vec2(2.2, r * 1.55));
    painter.rect_filled(bar, CornerRadius::same(1), color);
    let pts = vec![
        pos2(center.x + r * 0.55, center.y),
        pos2(center.x - r * 0.85, center.y - r * 0.82),
        pos2(center.x - r * 0.85, center.y + r * 0.82),
    ];
    painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
}

pub fn draw_timer_icon(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    let stroke = Stroke::new(1.4_f32, color);
    painter.circle_stroke(center, radius, stroke);
    // Top crown
    painter.line_segment(
        [
            pos2(center.x - radius * 0.35, center.y - radius - 2.0),
            pos2(center.x + radius * 0.35, center.y - radius - 2.0),
        ],
        stroke,
    );
    // Clock hand
    painter.line_segment([center, pos2(center.x + radius * 0.42, center.y - radius * 0.42)], stroke);
}

pub fn draw_reset_icon(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    let stroke = Stroke::new(1.5_f32, color);
    let mut pts = Vec::with_capacity(18);
    for i in 0..=16 {
        let angle = -0.5 + (i as f32 / 16.0) * std::f32::consts::PI * 1.55;
        pts.push(pos2(
            center.x + radius * angle.cos(),
            center.y + radius * angle.sin(),
        ));
    }
    painter.add(Shape::line(pts, stroke));
    // Arrowhead
    let tip = pos2(center.x + radius * (-0.5_f32).cos(), center.y + radius * (-0.5_f32).sin());
    painter.line_segment([tip, pos2(tip.x - 3.5, tip.y - 1.0)], stroke);
    painter.line_segment([tip, pos2(tip.x + 1.0, tip.y - 3.8)], stroke);
}

pub fn draw_eye_icon(painter: &Painter, center: Pos2, size: f32, hidden: bool, color: Color32) {
    let rx = size * 0.56;
    let ry = size * 0.32;
    let stroke = Stroke::new(1.3_f32, color);
    let mut top = Vec::with_capacity(9);
    let mut bot = Vec::with_capacity(9);
    for i in 0..=8 {
        let t = -1.0 + 2.0 * (i as f32 / 8.0);
        let y_off = (1.0 - t * t).max(0.0).sqrt() * ry;
        top.push(pos2(center.x + t * rx, center.y - y_off));
        bot.push(pos2(center.x + t * rx, center.y + y_off));
    }
    painter.add(Shape::line(top, stroke));
    painter.add(Shape::line(bot, stroke));
    painter.circle_filled(center, size * 0.16, color);
    if hidden {
        painter.line_segment(
            [
                pos2(center.x - rx * 0.85, center.y + ry * 1.15),
                pos2(center.x + rx * 0.85, center.y - ry * 1.15),
            ],
            Stroke::new(1.5_f32, color),
        );
    }
}

pub fn draw_speaker(painter: &Painter, center: Pos2, size: f32, muted: bool, color: Color32) {
    let r = size * 0.45;
    let cone = vec![
        pos2(center.x - r * 0.85, center.y - r * 0.35),
        pos2(center.x - r * 0.35, center.y - r * 0.35),
        pos2(center.x + r * 0.2, center.y - r * 0.82),
        pos2(center.x + r * 0.2, center.y + r * 0.82),
        pos2(center.x - r * 0.35, center.y + r * 0.35),
        pos2(center.x - r * 0.85, center.y + r * 0.35),
    ];
    painter.add(Shape::convex_polygon(cone, color, Stroke::NONE));

    let stroke = Stroke::new(1.3_f32, color);
    if muted {
        painter.line_segment(
            [pos2(center.x + r * 0.45, center.y - r * 0.35), pos2(center.x + r * 0.95, center.y + r * 0.35)],
            stroke,
        );
        painter.line_segment(
            [pos2(center.x + r * 0.95, center.y - r * 0.35), pos2(center.x + r * 0.45, center.y + r * 0.35)],
            stroke,
        );
    } else {
        painter.line_segment(
            [pos2(center.x + r * 0.5, center.y - r * 0.38), pos2(center.x + r * 0.5, center.y + r * 0.38)],
            stroke,
        );
        painter.line_segment(
            [pos2(center.x + r * 0.85, center.y - r * 0.62), pos2(center.x + r * 0.85, center.y + r * 0.62)],
            stroke,
        );
    }
}

pub fn draw_bolt(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.5;
    let pts = vec![
        pos2(center.x + r * 0.15, center.y - r),
        pos2(center.x - r * 0.55, center.y + r * 0.08),
        pos2(center.x + r * 0.02, center.y + r * 0.08),
        pos2(center.x - r * 0.18, center.y + r),
        pos2(center.x + r * 0.55, center.y - r * 0.08),
        pos2(center.x - r * 0.02, center.y - r * 0.08),
    ];
    painter.add(Shape::line(pts, Stroke::new(1.7_f32, color)));
}

pub fn draw_disc(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    painter.circle_stroke(center, radius, Stroke::new(1.4_f32, color));
    painter.circle_filled(center, radius * 0.28, color);
}

pub fn draw_truedepth_camera(painter: &Painter, center: Pos2) {
    painter.circle_filled(center, 5.2, Color32::from_rgb(14, 17, 25));
    painter.circle_stroke(center, 5.2, Stroke::new(0.8_f32, Color32::from_white_alpha(20)));
    painter.circle_filled(center, 2.5, Color32::from_rgb(28, 42, 74));
    painter.circle_filled(pos2(center.x - 1.1, center.y - 1.1), 0.9, Color32::from_rgba_unmultiplied(120, 170, 255, 130));
}
