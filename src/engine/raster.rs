use std::collections::VecDeque;
use std::path::Path;

use iced::{Color, Point, Rectangle, Size};
use image::imageops::FilterType;
use image::{DynamicImage, ImageBuffer, Rgba, RgbaImage};

use crate::engine::capa::Capa;

// Max dimension on import so real-time CPU filters, blur and eraser stay responsive
const MAX_LADO_IMPORTACION: u32 = 1600;

// RGBA8 pixel buffer representing a raster canvas or layer image
#[derive(Clone)]
pub struct Lienzo {
    pub ancho: u32,
    pub alto: u32,
    // Each pixel occupies 4 consecutive bytes: [R, G, B, A]
    pub pixeles: Vec<u8>,
    pub last_point: Option<Point>,
}

impl Lienzo {
    // Creates a transparent raster buffer with overflow-safe byte allocation
    pub fn new(ancho: u32, alto: u32) -> Self {
        let total_bytes = (ancho as usize)
            .checked_mul(alto as usize)
            .and_then(|total_pixeles| total_pixeles.checked_mul(4))
            .expect("Canvas dimensions exceed maximum allowed size");

        Self {
            ancho,
            alto,
            pixeles: vec![0; total_bytes],
            last_point: None,
        }
    }

    // Creates a raster buffer filled with a uniform color
    pub fn con_fondo(ancho: u32, alto: u32, color: Color) -> Self {
        let mut lienzo = Self::new(ancho, alto);
        let r = (color.r * 255.0).round().clamp(0.0, 255.0) as u8;
        let g = (color.g * 255.0).round().clamp(0.0, 255.0) as u8;
        let b = (color.b * 255.0).round().clamp(0.0, 255.0) as u8;
        let a = (color.a * 255.0).round().clamp(0.0, 255.0) as u8;

        for chunk in lienzo.pixeles.chunks_exact_mut(4) {
            chunk[0] = r;
            chunk[1] = g;
            chunk[2] = b;
            chunk[3] = a;
        }
        lienzo
    }

    // Loads PNG, JPG, WebP or BMP from disk into an RGBA8 buffer
    pub fn desde_archivo(ruta: &Path) -> Result<Self, String> {
        let mut img =
            image::open(ruta).map_err(|err| format!("Failed to open image: {err}"))?;

        if img.width() > MAX_LADO_IMPORTACION || img.height() > MAX_LADO_IMPORTACION {
            img = img.resize(
                MAX_LADO_IMPORTACION,
                MAX_LADO_IMPORTACION,
                FilterType::Triangle,
            );
        }

        let rgba = img.to_rgba8();
        let (ancho, alto) = rgba.dimensions();

        Ok(Self {
            ancho,
            alto,
            pixeles: rgba.into_raw(),
            last_point: None,
        })
    }

    // Saves the RGBA8 buffer to disk (converts to RGB8 for JPEG)
    pub fn guardar_como(&self, ruta: &Path) -> Result<(), String> {
        let rgba: RgbaImage =
            ImageBuffer::from_raw(self.ancho, self.alto, self.pixeles.clone())
                .ok_or_else(|| "Invalid pixel buffer".to_string())?;

        let ext = ruta
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("png")
            .to_ascii_lowercase();

        if ext == "jpg" || ext == "jpeg" {
            let rgb = DynamicImage::ImageRgba8(rgba).to_rgb8();
            rgb.save(ruta)
                .map_err(|err| format!("Failed to save JPEG: {err}"))
        } else {
            rgba.save(ruta)
                .map_err(|err| format!("Failed to save image: {err}"))
        }
    }

    pub fn obtener_pixel(&self, x: u32, y: u32) -> Option<Rgba<u8>> {
        if x >= self.ancho || y >= self.alto {
            return None;
        }
        let idx = ((y * self.ancho + x) * 4) as usize;
        Some(Rgba([
            self.pixeles[idx],
            self.pixeles[idx + 1],
            self.pixeles[idx + 2],
            self.pixeles[idx + 3],
        ]))
    }

    pub fn rotar_90_derecha(&self) -> Self {
        let mut salida = Self::new(self.alto, self.ancho);
        for y in 0..self.alto {
            for x in 0..self.ancho {
                let src = ((y * self.ancho + x) * 4) as usize;
                let nx = self.alto - 1 - y;
                let ny = x;
                let dst = ((ny * salida.ancho + nx) * 4) as usize;
                salida.pixeles[dst..dst + 4].copy_from_slice(&self.pixeles[src..src + 4]);
            }
        }
        salida
    }

    pub fn rotar_90_izquierda(&self) -> Self {
        let mut salida = Self::new(self.alto, self.ancho);
        for y in 0..self.alto {
            for x in 0..self.ancho {
                let src = ((y * self.ancho + x) * 4) as usize;
                let nx = y;
                let ny = self.ancho - 1 - x;
                let dst = ((ny * salida.ancho + nx) * 4) as usize;
                salida.pixeles[dst..dst + 4].copy_from_slice(&self.pixeles[src..src + 4]);
            }
        }
        salida
    }

    pub fn voltear_horizontal(&self) -> Self {
        let mut salida = Self::new(self.ancho, self.alto);
        for y in 0..self.alto {
            for x in 0..self.ancho {
                let src = ((y * self.ancho + x) * 4) as usize;
                let nx = self.ancho - 1 - x;
                let dst = ((y * self.ancho + nx) * 4) as usize;
                salida.pixeles[dst..dst + 4].copy_from_slice(&self.pixeles[src..src + 4]);
            }
        }
        salida
    }

    pub fn voltear_vertical(&self) -> Self {
        let mut salida = Self::new(self.ancho, self.alto);
        let fila_bytes = (self.ancho * 4) as usize;
        for y in 0..self.alto {
            let src = y as usize * fila_bytes;
            let dst = (self.alto - 1 - y) as usize * fila_bytes;
            salida.pixeles[dst..dst + fila_bytes]
                .copy_from_slice(&self.pixeles[src..src + fila_bytes]);
        }
        salida
    }

    // Crops a sub-rectangle with minimum 2x2 pixel bounds
    pub fn recortar(&self, x0: u32, y0: u32, ancho: u32, alto: u32) -> Option<Self> {
        let x0 = x0.min(self.ancho.saturating_sub(1));
        let y0 = y0.min(self.alto.saturating_sub(1));
        let w = ancho.min(self.ancho - x0);
        let h = alto.min(self.alto - y0);

        if w < 2 || h < 2 {
            return None;
        }

        let mut salida = Self::new(w, h);
        let fila_bytes = (w * 4) as usize;
        for y in 0..h {
            let src = (((y0 + y) * self.ancho + x0) * 4) as usize;
            let dst = (y * w * 4) as usize;
            salida.pixeles[dst..dst + fila_bytes]
                .copy_from_slice(&self.pixeles[src..src + fila_bytes]);
        }
        Some(salida)
    }

    // Clears pixels inside a rectangle to transparent (used by Delete Selection & Cut)
    pub fn borrar_rectangulo(&mut self, x0: u32, y0: u32, ancho: u32, alto: u32) -> bool {
        let x_ini = x0.min(self.ancho);
        let y_ini = y0.min(self.alto);
        let x_fin = x0.saturating_add(ancho).min(self.ancho);
        let y_fin = y0.saturating_add(alto).min(self.alto);
        if x_ini >= x_fin || y_ini >= y_fin {
            return false;
        }

        let mut cambio = false;
        for y in y_ini..y_fin {
            for x in x_ini..x_fin {
                let idx = ((y * self.ancho + x) * 4) as usize;
                if self.pixeles[idx + 3] != 0 {
                    self.pixeles[idx..idx + 4].copy_from_slice(&[0, 0, 0, 0]);
                    cambio = true;
                }
            }
        }
        cambio
    }

    // Fills a rectangle with alpha-blended color
    pub fn rellenar_rectangulo(&mut self, x0: u32, y0: u32, ancho: u32, alto: u32, color: Rgba<u8>) {
        let x_ini = x0.min(self.ancho);
        let y_ini = y0.min(self.alto);
        let x_fin = x0.saturating_add(ancho).min(self.ancho);
        let y_fin = y0.saturating_add(alto).min(self.alto);
        for y in y_ini..y_fin {
            for x in x_ini..x_fin {
                self.mezclar_pixel(x as i32, y as i32, color);
            }
        }
    }

    // Erases pixels inside a circular brush segment (makes them transparent)
    pub fn borrar_segmento(&mut self, a: Point, b: Point, radio: f32) -> bool {
        let dx = b.x - a.x;
        let dy = b.y - a.y;
        let dist = (dx * dx + dy * dy).sqrt();
        let r = radio.max(1.0);
        let r2 = r * r;
        let paso = (r * 0.4).max(1.0);
        let pasos = (dist / paso).ceil().max(1.0) as usize;

        let mut cambio = false;
        for i in 0..=pasos {
            let t = i as f32 / pasos as f32;
            let cx = a.x + dx * t;
            let cy = a.y + dy * t;
            let min_x = (cx - r).floor().max(0.0) as u32;
            let max_x = (cx + r).ceil().min(self.ancho.saturating_sub(1) as f32) as u32;
            let min_y = (cy - r).floor().max(0.0) as u32;
            let max_y = (cy + r).ceil().min(self.alto.saturating_sub(1) as f32) as u32;

            for y in min_y..=max_y {
                let ddy = y as f32 - cy;
                for x in min_x..=max_x {
                    let ddx = x as f32 - cx;
                    if ddx * ddx + ddy * ddy <= r2 {
                        let idx = ((y * self.ancho + x) * 4) as usize;
                        if self.pixeles[idx + 3] != 0 {
                            self.pixeles[idx..idx + 4].copy_from_slice(&[0, 0, 0, 0]);
                            cambio = true;
                        }
                    }
                }
            }
        }
        cambio
    }

    // Contiguous flood fill (Paint Bucket) with color tolerance
    pub fn relleno_inundacion(&mut self, sx: u32, sy: u32, color: Rgba<u8>, tolerancia: u8) -> bool {
        let Some(objetivo) = self.obtener_pixel(sx, sy) else {
            return false;
        };
        if objetivo == color {
            return false;
        }

        let w = self.ancho as usize;
        let h = self.alto as usize;
        let mut visitado = vec![false; w * h];
        let mut cola = VecDeque::new();
        cola.push_back((sx as usize, sy as usize));
        visitado[sy as usize * w + sx as usize] = true;

        let tol = tolerancia as i16;
        let coincide = |px: &[u8]| -> bool {
            (px[0] as i16 - objetivo[0] as i16).abs() <= tol
                && (px[1] as i16 - objetivo[1] as i16).abs() <= tol
                && (px[2] as i16 - objetivo[2] as i16).abs() <= tol
                && (px[3] as i16 - objetivo[3] as i16).abs() <= tol
        };

        let mut cambio = false;
        while let Some((x, y)) = cola.pop_front() {
            let idx = (y * w + x) * 4;
            if !coincide(&self.pixeles[idx..idx + 4]) {
                continue;
            }
            self.mezclar_pixel(x as i32, y as i32, color);
            cambio = true;

            let vecinos = [
                (x.wrapping_sub(1), y, x > 0),
                (x + 1, y, x + 1 < w),
                (x, y.wrapping_sub(1), y > 0),
                (x, y + 1, y + 1 < h),
            ];
            for (nx, ny, valido) in vecinos {
                if valido {
                    let pos = ny * w + nx;
                    if !visitado[pos] {
                        visitado[pos] = true;
                        cola.push_back((nx, ny));
                    }
                }
            }
        }
        cambio
    }

    // Alpha-blends a single pixel over the buffer
    pub fn mezclar_pixel(&mut self, x: i32, y: i32, color: Rgba<u8>) {
        if x < 0 || y < 0 || x >= self.ancho as i32 || y >= self.alto as i32 {
            return;
        }
        let a_src = color[3] as f32 / 255.0;
        if a_src <= 0.0 {
            return;
        }

        let idx = ((y as u32 * self.ancho + x as u32) * 4) as usize;
        let a_dst = self.pixeles[idx + 3] as f32 / 255.0;
        let a_out = a_src + a_dst * (1.0 - a_src);
        if a_out <= f32::EPSILON {
            return;
        }

        for c in 0..3 {
            let cs = color[c] as f32 / 255.0;
            let cd = self.pixeles[idx + c] as f32 / 255.0;
            let co = (cs * a_src + cd * a_dst * (1.0 - a_src)) / a_out;
            self.pixeles[idx + c] = (co * 255.0).round().clamp(0.0, 255.0) as u8;
        }
        self.pixeles[idx + 3] = (a_out * 255.0).round().clamp(0.0, 255.0) as u8;
    }

    pub fn pintar_disco(&mut self, cx: f32, cy: f32, radio: f32, color: Rgba<u8>) {
        let r = radio.max(0.5);
        let r2 = r * r;
        let min_x = (cx - r).floor() as i32;
        let max_x = (cx + r).ceil() as i32;
        let min_y = (cy - r).floor() as i32;
        let max_y = (cy + r).ceil() as i32;

        for y in min_y..=max_y {
            let dy = y as f32 - cy;
            for x in min_x..=max_x {
                let dx = x as f32 - cx;
                if dx * dx + dy * dy <= r2 {
                    self.mezclar_pixel(x, y, color);
                }
            }
        }
    }

    pub fn pintar_segmento(&mut self, a: Point, b: Point, grosor: f32, color: Rgba<u8>) {
        let dx = b.x - a.x;
        let dy = b.y - a.y;
        let dist = (dx * dx + dy * dy).sqrt();
        let radio = (grosor * 0.5).max(0.5);
        let paso = (radio * 0.45).max(0.75);
        let pasos = (dist / paso).ceil().max(1.0) as usize;

        for i in 0..=pasos {
            let t = i as f32 / pasos as f32;
            self.pintar_disco(a.x + dx * t, a.y + dy * t, radio, color);
        }
    }

    // Composites another Lienzo scaled into target_rect onto self
    pub fn componer_escalado(&mut self, origen: &Lienzo, destino: Rectangle) {
        if origen.ancho == 0 || origen.alto == 0 || destino.width < 1.0 || destino.height < 1.0 {
            return;
        }

        let x_ini = destino.x.floor().max(0.0) as i32;
        let y_ini = destino.y.floor().max(0.0) as i32;
        let x_fin = (destino.x + destino.width)
            .ceil()
            .min(self.ancho as f32) as i32;
        let y_fin = (destino.y + destino.height)
            .ceil()
            .min(self.alto as f32) as i32;

        for y in y_ini..y_fin {
            let v = ((y as f32 - destino.y) / destino.height).clamp(0.0, 0.9999);
            let sy = (v * origen.alto as f32) as u32;
            for x in x_ini..x_fin {
                let u = ((x as f32 - destino.x) / destino.width).clamp(0.0, 0.9999);
                let sx = (u * origen.ancho as f32) as u32;
                if let Some(px) = origen.obtener_pixel(sx, sy) {
                    self.mezclar_pixel(x, y, px);
                }
            }
        }
    }
}

// Preset quick filters for photo layers
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FiltroFoto {
    #[default]
    Ninguno,
    BlancoYNegro,
    Sepia,
    Invertir,
    AltoContraste,
    Frio,
}

impl FiltroFoto {
    pub fn nombre(self) -> &'static str {
        match self {
            FiltroFoto::Ninguno => "Normal",
            FiltroFoto::BlancoYNegro => "B&W",
            FiltroFoto::Sepia => "Sepia",
            FiltroFoto::Invertir => "Invert",
            FiltroFoto::AltoContraste => "Contrast+",
            FiltroFoto::Frio => "Cool",
        }
    }
}

// Non-destructive adjustments stored per image layer
#[derive(Debug, Clone, PartialEq)]
pub struct AjustesFoto {
    pub brillo: f32,      // -100.0..=100.0
    pub contraste: f32,   // -100.0..=100.0
    pub saturacion: f32,  // -100.0..=100.0
    pub temperatura: f32, // -100.0..=100.0
    pub desenfoque: u8,   // 0..=6 px
    pub filtro: FiltroFoto,
}

impl Default for AjustesFoto {
    fn default() -> Self {
        Self {
            brillo: 0.0,
            contraste: 0.0,
            saturacion: 0.0,
            temperatura: 0.0,
            desenfoque: 0,
            filtro: FiltroFoto::Ninguno,
        }
    }
}

// Normalized crop region [0.0..=1.0] relative to the active layer's image rectangle
#[derive(Debug, Clone, Copy)]
pub struct RecorteNormalizado {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

impl RecorteNormalizado {
    pub fn rect_ordenado(self) -> (f32, f32, f32, f32) {
        let min_x = self.x0.min(self.x1).clamp(0.0, 1.0);
        let max_x = self.x0.max(self.x1).clamp(0.0, 1.0);
        let min_y = self.y0.min(self.y1).clamp(0.0, 1.0);
        let max_y = self.y0.max(self.y1).clamp(0.0, 1.0);
        (min_x, min_y, max_x - min_x, max_y - min_y)
    }

    pub fn es_valido(self) -> bool {
        let (_, _, w, h) = self.rect_ordenado();
        w > 0.02 && h > 0.02
    }
}

// Fits an image cleanly centered inside canvas bounds on initial import
pub fn calcular_rect_foto(bounds: Rectangle, ancho_foto: u32, alto_foto: u32) -> Rectangle {
    let margen = 24.0;
    let disp_w = (bounds.width - margen * 2.0).max(40.0);
    let disp_h = (bounds.height - margen * 2.0).max(40.0);

    let fw = ancho_foto.max(1) as f32;
    let fh = alto_foto.max(1) as f32;
    let escala = (disp_w / fw).min(disp_h / fh).min(1.0);

    let w = fw * escala;
    let h = fh * escala;
    let x = (bounds.width - w) * 0.5;
    let y = (bounds.height - h) * 0.5;

    Rectangle::new(Point::new(x, y), Size::new(w, h))
}

// Processes base pixels with brightness, contrast, saturation, temperature, filter, blur & layer opacity
pub fn procesar_imagen(base: &Lienzo, ajustes: &AjustesFoto, opacidad_capa: f32) -> Lienzo {
    let mut salida = aplicar_ajustes_y_filtro(base, ajustes, opacidad_capa);
    if ajustes.desenfoque > 0 {
        salida = aplicar_desenfoque_caja(&salida, ajustes.desenfoque as usize);
    }
    salida
}

// Exports all visible layers (images + vector strokes in exact z-order) to a flat image file
pub fn exportar_capas_compuestas(
    ruta: &Path,
    capas: &[Capa],
    fondo: Color,
    tamano_lienzo: Size,
) -> Result<(), String> {
    let w = tamano_lienzo.width.round().clamp(320.0, 4096.0) as u32;
    let h = tamano_lienzo.height.round().clamp(240.0, 4096.0) as u32;
    let mut salida = Lienzo::con_fondo(w, h, fondo);

    for capa in capas {
        if !capa.visible || capa.opacidad <= 0.001 {
            continue;
        }

        if let Some(img) = &capa.imagen {
            salida.componer_escalado(&img.procesada, img.rectangulo());
        }

        for trazo in &capa.trazos {
            let alfa = (trazo.color.a * capa.opacidad).clamp(0.0, 1.0);
            let color_px = Rgba([
                (trazo.color.r * 255.0).round().clamp(0.0, 255.0) as u8,
                (trazo.color.g * 255.0).round().clamp(0.0, 255.0) as u8,
                (trazo.color.b * 255.0).round().clamp(0.0, 255.0) as u8,
                (alfa * 255.0).round().clamp(0.0, 255.0) as u8,
            ]);

            if trazo.puntos.len() == 1 {
                let p = trazo.puntos[0];
                salida.pintar_disco(p.x, p.y, (trazo.grosor * 0.5).max(0.75), color_px);
            } else {
                for par in trazo.puntos.windows(2) {
                    salida.pintar_segmento(par[0], par[1], trazo.grosor, color_px);
                }
            }
        }
    }

    salida.guardar_como(ruta)
}

fn aplicar_ajustes_y_filtro(base: &Lienzo, ajustes: &AjustesFoto, opacidad_capa: f32) -> Lienzo {
    let mut salida = Lienzo::new(base.ancho, base.alto);

    let brillo = ajustes.brillo / 100.0;
    let c = (ajustes.contraste / 100.0).clamp(-0.95, 1.0);
    let factor_contraste = (1.0 + c) / (1.0 - c * 0.85);
    let factor_sat = (1.0 + ajustes.saturacion / 100.0).max(0.0);
    let temp = ajustes.temperatura / 100.0;
    let opacidad = opacidad_capa.clamp(0.0, 1.0);

    for (src, dst) in base
        .pixeles
        .chunks_exact(4)
        .zip(salida.pixeles.chunks_exact_mut(4))
    {
        let mut r = src[0] as f32 / 255.0;
        let mut g = src[1] as f32 / 255.0;
        let mut b = src[2] as f32 / 255.0;
        let a = (src[3] as f32 / 255.0) * opacidad;

        r += temp * 0.14;
        g += temp * 0.03;
        b -= temp * 0.14;

        r = (r - 0.5) * factor_contraste + 0.5 + brillo * 0.45;
        g = (g - 0.5) * factor_contraste + 0.5 + brillo * 0.45;
        b = (b - 0.5) * factor_contraste + 0.5 + brillo * 0.45;

        let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        r = luma + (r - luma) * factor_sat;
        g = luma + (g - luma) * factor_sat;
        b = luma + (b - luma) * factor_sat;

        match ajustes.filtro {
            FiltroFoto::Ninguno => {}
            FiltroFoto::BlancoYNegro => {
                let gris = (0.2126 * r + 0.7152 * g + 0.0722 * b).clamp(0.0, 1.0);
                r = gris;
                g = gris;
                b = gris;
            }
            FiltroFoto::Sepia => {
                let nr = r * 0.393 + g * 0.769 + b * 0.189;
                let ng = r * 0.349 + g * 0.686 + b * 0.168;
                let nb = r * 0.272 + g * 0.534 + b * 0.131;
                r = nr;
                g = ng;
                b = nb;
            }
            FiltroFoto::Invertir => {
                r = 1.0 - r.clamp(0.0, 1.0);
                g = 1.0 - g.clamp(0.0, 1.0);
                b = 1.0 - b.clamp(0.0, 1.0);
            }
            FiltroFoto::AltoContraste => {
                r = (r - 0.5) * 1.45 + 0.5;
                g = (g - 0.5) * 1.45 + 0.5;
                b = (b - 0.5) * 1.45 + 0.5;
            }
            FiltroFoto::Frio => {
                r *= 0.90;
                g *= 0.98;
                b = b * 1.12 + 0.04;
            }
        }

        dst[0] = (r.clamp(0.0, 1.0) * 255.0).round() as u8;
        dst[1] = (g.clamp(0.0, 1.0) * 255.0).round() as u8;
        dst[2] = (b.clamp(0.0, 1.0) * 255.0).round() as u8;
        dst[3] = (a.clamp(0.0, 1.0) * 255.0).round() as u8;
    }

    salida
}

fn aplicar_desenfoque_caja(origen: &Lienzo, radio: usize) -> Lienzo {
    if radio == 0 || origen.ancho == 0 || origen.alto == 0 {
        return origen.clone();
    }

    let w = origen.ancho as usize;
    let h = origen.alto as usize;
    let ventana = (radio * 2 + 1) as u32;

    let mut temp = vec![0u8; origen.pixeles.len()];
    let mut salida = Lienzo::new(origen.ancho, origen.alto);

    for y in 0..h {
        let fila = y * w;
        for x in 0..w {
            let mut sum = [0u32; 4];
            for dx in -(radio as isize)..=(radio as isize) {
                let sx = (x as isize + dx).clamp(0, w as isize - 1) as usize;
                let idx = (fila + sx) * 4;
                sum[0] += origen.pixeles[idx] as u32;
                sum[1] += origen.pixeles[idx + 1] as u32;
                sum[2] += origen.pixeles[idx + 2] as u32;
                sum[3] += origen.pixeles[idx + 3] as u32;
            }
            let dst = (fila + x) * 4;
            temp[dst] = (sum[0] / ventana) as u8;
            temp[dst + 1] = (sum[1] / ventana) as u8;
            temp[dst + 2] = (sum[2] / ventana) as u8;
            temp[dst + 3] = (sum[3] / ventana) as u8;
        }
    }

    for y in 0..h {
        for x in 0..w {
            let mut sum = [0u32; 4];
            for dy in -(radio as isize)..=(radio as isize) {
                let sy = (y as isize + dy).clamp(0, h as isize - 1) as usize;
                let idx = (sy * w + x) * 4;
                sum[0] += temp[idx] as u32;
                sum[1] += temp[idx + 1] as u32;
                sum[2] += temp[idx + 2] as u32;
                sum[3] += temp[idx + 3] as u32;
            }
            let dst = (y * w + x) * 4;
            salida.pixeles[dst] = (sum[0] / ventana) as u8;
            salida.pixeles[dst + 1] = (sum[1] / ventana) as u8;
            salida.pixeles[dst + 2] = (sum[2] / ventana) as u8;
            salida.pixeles[dst + 3] = (sum[3] / ventana) as u8;
        }
    }

    salida
}
