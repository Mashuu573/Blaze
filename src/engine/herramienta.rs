use iced::Color;

use crate::engine::color::EstadoColor;

// Core Photoshop-style tools available in the left vertical toolbar
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Herramienta {
    Mover,
    Seleccionar,
    #[default]
    Dibujar,
    Borrar,
    Rellenar,
    Cuentagotas,
    Recortar,
}

impl Herramienta {
    // English display name for tooltips and status bar
    pub fn nombre(self) -> &'static str {
        match self {
            Herramienta::Mover => "Move",
            Herramienta::Seleccionar => "Select",
            Herramienta::Dibujar => "Brush",
            Herramienta::Borrar => "Eraser",
            Herramienta::Rellenar => "Fill",
            Herramienta::Cuentagotas => "Eyedropper",
            Herramienta::Recortar => "Crop",
        }
    }

    // Standard Photoshop keyboard shortcut
    pub fn atajo(self) -> &'static str {
        match self {
            Herramienta::Mover => "V",
            Herramienta::Seleccionar => "M",
            Herramienta::Dibujar => "B",
            Herramienta::Borrar => "E",
            Herramienta::Rellenar => "G",
            Herramienta::Cuentagotas => "I",
            Herramienta::Recortar => "C",
        }
    }
}

// Canvas artboard background surface
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FondoLienzo {
    #[default]
    Papel,
    Oscuro,
}

impl FondoLienzo {
    pub fn color_fondo(self) -> Color {
        match self {
            FondoLienzo::Papel => Color::from_rgb8(0xF7, 0xF7, 0xF5),
            FondoLienzo::Oscuro => Color::from_rgb8(0x1C, 0x1C, 0x1F),
        }
    }

    pub fn color_cuadricula(self) -> Color {
        match self {
            FondoLienzo::Papel => Color::from_rgba8(0x70, 0x70, 0x74, 0.22),
            FondoLienzo::Oscuro => Color::from_rgba8(0x9A, 0x9A, 0xA2, 0.16),
        }
    }

    pub fn color_contraste_puntero(self) -> Color {
        match self {
            FondoLienzo::Papel => Color::from_rgba8(0x16, 0x16, 0x18, 0.85),
            FondoLienzo::Oscuro => Color::from_rgba8(0xF0, 0xF0, 0xF2, 0.85),
        }
    }

    pub fn color_interno_puntero(self) -> Color {
        match self {
            FondoLienzo::Papel => Color::from_rgba8(0xFF, 0xFF, 0xFF, 0.85),
            FondoLienzo::Oscuro => Color::from_rgba8(0x12, 0x12, 0x14, 0.85),
        }
    }
}

// Active tool, brush/eraser, color and canvas surface settings
#[derive(Debug, Clone)]
pub struct ConfigPincel {
    pub herramienta: Herramienta,
    pub grosor_pincel: f32,
    pub radio_borrador: f32,
    pub opacidad: f32,
    pub color: EstadoColor,
    pub fondo_lienzo: FondoLienzo,
    pub mostrar_cuadricula: bool,
}

impl Default for ConfigPincel {
    fn default() -> Self {
        Self {
            herramienta: Herramienta::Dibujar,
            grosor_pincel: 4.0,
            radio_borrador: 18.0,
            opacidad: 1.0,
            color: EstadoColor::default(),
            fondo_lienzo: FondoLienzo::Papel,
            mostrar_cuadricula: false,
        }
    }
}

impl ConfigPincel {
    pub fn color_con_opacidad(&self) -> Color {
        self.color.rgb.a_color(self.opacidad.clamp(0.05, 1.0))
    }

    pub fn radio_puntero(&self) -> f32 {
        match self.herramienta {
            Herramienta::Dibujar => (self.grosor_pincel * 0.5).max(2.5),
            Herramienta::Borrar => self.radio_borrador.max(4.0),
            _ => 6.0,
        }
    }

    pub fn tamano_activo(&self) -> f32 {
        match self.herramienta {
            Herramienta::Borrar => self.radio_borrador,
            _ => self.grosor_pincel,
        }
    }

    pub fn establecer_tamano_activo(&mut self, valor: f32) {
        match self.herramienta {
            Herramienta::Borrar => self.radio_borrador = valor.clamp(4.0, 80.0),
            _ => self.grosor_pincel = valor.clamp(1.0, 64.0),
        }
    }

    pub fn ajustar_tamano(&mut self, delta: f32) {
        let actual = self.tamano_activo();
        self.establecer_tamano_activo(actual + delta);
    }
}
