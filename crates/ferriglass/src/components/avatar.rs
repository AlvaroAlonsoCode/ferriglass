use egui::{
    Align2, Color32, FontId, Image, ImageSource, Response, Role, Sense, Ui, Vec2, Widget,
    WidgetInfo,
};

use crate::{Glass, GlassTheme};

/// A round picture of a person, or their initials.
#[must_use = "add it with ui.add"]
pub struct Avatar<'a> {
    name: String,
    image: Option<ImageSource<'a>>,
    size: f32,
}

impl<'a> Avatar<'a> {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            image: None,
            size: 36.0,
        }
    }

    pub fn image(mut self, image: impl Into<ImageSource<'a>>) -> Self {
        self.image = Some(image.into());
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl Widget for Avatar<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let colors = GlassTheme::colors(ui);
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(self.size), Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Image, ui.is_enabled(), &self.name));
        if !ui.is_rect_visible(rect) {
            return response;
        }
        if let Some(image) = self.image {
            Image::new(image)
                .corner_radius(self.size / 2.0)
                .paint_at(ui, rect);
            return response;
        }

        // The same name always gets the same colour.
        let tints = [
            Color32::from_rgb(0, 102, 204),
            Color32::from_rgb(142, 60, 190),
            Color32::from_rgb(190, 50, 90),
            Color32::from_rgb(0, 118, 100),
            Color32::from_rgb(176, 78, 0),
        ];
        let sum: usize = self.name.bytes().map(usize::from).sum();
        let mut material = colors
            .regular
            .with_tint(tints[sum % tints.len()].gamma_multiply(0.85));
        material.shadow_blur = 5.0;
        Glass::new(material)
            .radius(self.size)
            .paint(ui.painter(), rect);
        let words: Vec<&str> = self.name.split_whitespace().collect();
        let initials: String = match words.as_slice() {
            [] => String::new(),
            [only] => only.chars().take(1).collect(),
            [first, .., last] => first.chars().take(1).chain(last.chars().take(1)).collect(),
        };
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            initials.to_uppercase(),
            FontId::proportional(self.size * 0.4),
            Color32::WHITE,
        );
        response
    }
}
