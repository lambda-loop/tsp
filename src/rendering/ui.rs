use macroquad::{
    prelude::*,
    ui::{Id, Skin, root_ui, widgets::Editbox},
};

const INPUT_FONT_SIZE: u16 = 22;

pub struct Layout {
    pub width: f32,
    pub height: f32,
    pub mouse: Vec2,
    scale: f32,
}

impl Layout {
    pub fn new() -> Self {
        let width = screen_width().max(1.0);
        let height = screen_height().max(1.0);
        let scale = (height / 680.0)
            .max(1.4)
            .min(width / 780.0)
            .min(height / 500.0);
        Self {
            width: width / scale,
            height: height / scale,
            mouse: Vec2::from(mouse_position()) / scale,
            scale,
        }
    }

    pub fn camera(&self) -> Camera2D {
        Camera2D {
            target: vec2(self.width / 2.0, self.height / 2.0),
            zoom: vec2(2.0 / self.width, 2.0 / self.height),
            ..Default::default()
        }
    }

    fn font_size(&self, size: u16) -> u16 {
        (f32::from(size) * self.scale).round().max(1.0) as u16
    }

    pub fn measure(&self, label: &str, size: u16) -> TextDimensions {
        measure_text(label, None, self.font_size(size), self.scale.recip())
    }

    pub fn text(&self, label: &str, x: f32, y: f32, size: u16, color: Color) {
        draw_text_ex(
            label,
            x,
            y,
            TextParams {
                font_size: self.font_size(size),
                font_scale: self.scale.recip(),
                color,
                ..Default::default()
            },
        );
    }

    pub fn button(&self, bounds: Rect, label: &str) -> bool {
        let hovered = bounds.contains(self.mouse);
        let color = if hovered { DARKBLUE } else { DARKGRAY };
        draw_rectangle(bounds.x, bounds.y, bounds.w, bounds.h, color);

        let font_size = 22;
        let text = self.measure(label, font_size);
        let x = bounds.x + (bounds.w - text.width) / 2.0;
        let y = bounds.y + (bounds.h - text.height) / 2.0 + text.offset_y;
        self.text(label, x, y, font_size, WHITE);

        hovered && is_mouse_button_pressed(MouseButton::Left)
    }

    pub fn editbox_skin(&self) -> Skin {
        let ui = root_ui();
        let mut skin = ui.default_skin();
        skin.editbox_style = ui
            .style_builder()
            .font_size(self.font_size(INPUT_FONT_SIZE))
            .color_selected(Color::from_rgba(200, 200, 200, 255))
            .build();
        skin
    }

    pub fn number_input(&self, bounds: Rect, id: Id, value: &mut String) {
        // Macroquad's widgets use window coordinates independently of the camera.
        Editbox::new(id, bounds.size() * self.scale)
            .position(bounds.point() * self.scale)
            .margin(vec2(2.0, (bounds.h - f32::from(INPUT_FONT_SIZE)) / 2.0) * self.scale)
            .multiline(false)
            .filter(&|c| c.is_ascii_digit())
            .ui(&mut root_ui(), value);
    }
}
