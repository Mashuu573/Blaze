use iced::Color;

// Cantidad máxima de colores recientes guardados en el historial
const MAX_COLORES_RECIENTES: usize = 10;

// Modo activo del selector de color en el panel de propiedades
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ModoColor {
    #[default]
    Disco,
    Rgb,
    Paleta,
}

// Representación exacta en canales RGB de 8 bits (0..=255)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorRgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl ColorRgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    // Convierte a Color de iced con opacidad configurable
    pub fn a_color(self, opacidad: f32) -> Color {
        Color::from_rgba8(self.r, self.g, self.b, opacidad.clamp(0.0, 1.0))
    }

    // Convierte a texto hexadecimal #RRGGBB
    pub fn a_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    // Intenta interpretar una cadena HEX (#RRGGBB o RRGGBB)
    pub fn desde_hex(texto: &str) -> Option<Self> {
        let limpio = texto.trim().trim_start_matches('#');
        if limpio.len() != 6 {
            return None;
        }
        let r = u8::from_str_radix(&limpio[0..2], 16).ok()?;
        let g = u8::from_str_radix(&limpio[2..4], 16).ok()?;
        let b = u8::from_str_radix(&limpio[4..6], 16).ok()?;
        Some(Self { r, g, b })
    }
}

// Representación HSV para operar el disco cromático sin perder matiz en grises
#[derive(Debug, Clone, Copy)]
pub struct ColorHsv {
    pub h: f32, // 0.0..360.0
    pub s: f32, // 0.0..=1.0
    pub v: f32, // 0.0..=1.0
}

impl ColorHsv {
    // Convierte HSV a RGB de 8 bits
    pub fn a_rgb(self) -> ColorRgb {
        let h = self.h.rem_euclid(360.0);
        let s = self.s.clamp(0.0, 1.0);
        let v = self.v.clamp(0.0, 1.0);

        let c = v * s;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = v - c;

        let (r1, g1, b1) = if h < 60.0 {
            (c, x, 0.0)
        } else if h < 120.0 {
            (x, c, 0.0)
        } else if h < 180.0 {
            (0.0, c, x)
        } else if h < 240.0 {
            (0.0, x, c)
        } else if h < 300.0 {
            (x, 0.0, c)
        } else {
            (c, 0.0, x)
        };

        ColorRgb {
            r: ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
            g: ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
            b: ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        }
    }

    // Convierte RGB a HSV conservando el matiz previo cuando el color es acromático
    pub fn desde_rgb(rgb: ColorRgb, matiz_previo: f32) -> Self {
        let r = rgb.r as f32 / 255.0;
        let g = rgb.g as f32 / 255.0;
        let b = rgb.b as f32 / 255.0;

        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;

        let h = if delta <= f32::EPSILON {
            matiz_previo
        } else if (max - r).abs() <= f32::EPSILON {
            60.0 * (((g - b) / delta).rem_euclid(6.0))
        } else if (max - g).abs() <= f32::EPSILON {
            60.0 * (((b - r) / delta) + 2.0)
        } else {
            60.0 * (((r - g) / delta) + 4.0)
        };

        let s = if max <= f32::EPSILON { 0.0 } else { delta / max };
        Self { h, s, v: max }
    }
}

// Estado completo del selector de color (RGB, HSV, campos de texto y recientes)
#[derive(Debug, Clone)]
pub struct EstadoColor {
    pub modo: ModoColor,
    pub rgb: ColorRgb,
    pub hsv: ColorHsv,
    pub entrada_r: String,
    pub entrada_g: String,
    pub entrada_b: String,
    pub entrada_hex: String,
    pub recientes: Vec<ColorRgb>,
}

impl Default for EstadoColor {
    fn default() -> Self {
        let inicial = ColorRgb::new(24, 24, 27);
        let hsv = ColorHsv::desde_rgb(inicial, 0.0);
        Self {
            modo: ModoColor::Disco,
            rgb: inicial,
            hsv,
            entrada_r: inicial.r.to_string(),
            entrada_g: inicial.g.to_string(),
            entrada_b: inicial.b.to_string(),
            entrada_hex: inicial.a_hex(),
            recientes: vec![inicial],
        }
    }
}

impl EstadoColor {
    // Actualiza desde RGB (paleta, deslizador o historial) sincronizando HSV y textos
    pub fn establecer_rgb(&mut self, rgb: ColorRgb, guardar_reciente: bool) {
        self.rgb = rgb;
        self.hsv = ColorHsv::desde_rgb(rgb, self.hsv.h);
        self.sincronizar_textos();
        if guardar_reciente {
            self.registrar_reciente(rgb);
        }
    }

    // Actualiza desde el disco cromático HSV sincronizando RGB y textos
    pub fn establecer_hsv(&mut self, h: f32, s: f32, v: f32) {
        self.hsv = ColorHsv {
            h: h.rem_euclid(360.0),
            s: s.clamp(0.0, 1.0),
            v: v.clamp(0.0, 1.0),
        };
        self.rgb = self.hsv.a_rgb();
        self.sincronizar_textos();
    }

    // Actualiza un canal individual a partir del campo de texto numérico (0..=255)
    pub fn actualizar_texto_canal(&mut self, canal: CanalRgb, texto: String) {
        let filtrado: String = texto.chars().filter(|c| c.is_ascii_digit()).take(3).collect();

        if let Ok(valor) = filtrado.parse::<u16>() {
            let clamped = valor.min(255) as u8;
            match canal {
                CanalRgb::R => self.rgb.r = clamped,
                CanalRgb::G => self.rgb.g = clamped,
                CanalRgb::B => self.rgb.b = clamped,
            }
            self.hsv = ColorHsv::desde_rgb(self.rgb, self.hsv.h);
            self.entrada_hex = self.rgb.a_hex();
        }

        match canal {
            CanalRgb::R => self.entrada_r = filtrado,
            CanalRgb::G => self.entrada_g = filtrado,
            CanalRgb::B => self.entrada_b = filtrado,
        }
    }

    // Actualiza el color al escribir un código hexadecimal (#RRGGBB)
    pub fn actualizar_texto_hex(&mut self, texto: String) {
        let filtrado: String = texto
            .chars()
            .filter(|c| *c == '#' || c.is_ascii_hexdigit())
            .take(7)
            .collect();
        self.entrada_hex = filtrado.to_uppercase();

        if let Some(rgb) = ColorRgb::desde_hex(&self.entrada_hex) {
            self.rgb = rgb;
            self.hsv = ColorHsv::desde_rgb(rgb, self.hsv.h);
            self.entrada_r = rgb.r.to_string();
            self.entrada_g = rgb.g.to_string();
            self.entrada_b = rgb.b.to_string();
            self.registrar_reciente(rgb);
        }
    }

    // Inserta el color al frente del historial evitando duplicados
    pub fn registrar_reciente(&mut self, rgb: ColorRgb) {
        self.recientes.retain(|&c| c != rgb);
        self.recientes.insert(0, rgb);
        if self.recientes.len() > MAX_COLORES_RECIENTES {
            self.recientes.truncate(MAX_COLORES_RECIENTES);
        }
    }

    // Sincroniza las entradas de texto con el valor RGB vigente
    fn sincronizar_textos(&mut self) {
        self.entrada_r = self.rgb.r.to_string();
        self.entrada_g = self.rgb.g.to_string();
        self.entrada_b = self.rgb.b.to_string();
        self.entrada_hex = self.rgb.a_hex();
    }
}

// Identificador de canal para edición numérica RGB
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanalRgb {
    R,
    G,
    B,
}

// Paleta ordenada por fila (grises, primarios, tonos tierra y claros) de 28 muestras
pub const PALETA_ESTUDIO: &[ColorRgb] = &[
    // Escala acromática
    ColorRgb::new(18, 18, 20),
    ColorRgb::new(56, 58, 64),
    ColorRgb::new(102, 106, 115),
    ColorRgb::new(152, 156, 165),
    ColorRgb::new(205, 208, 214),
    ColorRgb::new(242, 240, 236),
    ColorRgb::new(255, 255, 255),
    // Tonos saturados clásicos
    ColorRgb::new(214, 54, 48),
    ColorRgb::new(232, 118, 38),
    ColorRgb::new(232, 188, 42),
    ColorRgb::new(62, 166, 86),
    ColorRgb::new(42, 157, 168),
    ColorRgb::new(52, 108, 214),
    ColorRgb::new(138, 76, 196),
    // Tonos oscuros / sombreados
    ColorRgb::new(128, 30, 32),
    ColorRgb::new(146, 68, 24),
    ColorRgb::new(142, 108, 28),
    ColorRgb::new(34, 96, 56),
    ColorRgb::new(26, 92, 106),
    ColorRgb::new(30, 62, 134),
    ColorRgb::new(82, 42, 122),
    // Tonos suaves / pastel
    ColorRgb::new(236, 146, 142),
    ColorRgb::new(242, 182, 128),
    ColorRgb::new(240, 222, 138),
    ColorRgb::new(146, 212, 162),
    ColorRgb::new(138, 206, 214),
    ColorRgb::new(146, 180, 238),
    ColorRgb::new(192, 156, 226),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn convierte_rgb_hsv_y_hex() {
        let rgb = ColorRgb::new(214, 54, 48);
        assert_eq!(ColorRgb::desde_hex(&rgb.a_hex()), Some(rgb));

        let hsv = ColorHsv::desde_rgb(rgb, 0.0);
        let vuelta = hsv.a_rgb();
        assert!((vuelta.r as i16 - rgb.r as i16).abs() <= 1);
        assert!((vuelta.g as i16 - rgb.g as i16).abs() <= 1);
        assert!((vuelta.b as i16 - rgb.b as i16).abs() <= 1);
    }

    #[test]
    fn guarda_colores_recientes_sin_duplicar() {
        let mut estado = EstadoColor::default();
        let rojo = ColorRgb::new(200, 30, 30);
        let azul = ColorRgb::new(30, 80, 210);

        estado.establecer_rgb(rojo, true);
        estado.establecer_rgb(azul, true);
        estado.establecer_rgb(rojo, true);

        assert_eq!(estado.recientes[0], rojo);
        assert_eq!(estado.recientes[1], azul);
        assert_eq!(estado.recientes.iter().filter(|&&c| c == rojo).count(), 1);
    }
}
