use iced::widget::image::Handle;
use iced::{Point, Rectangle, Size};

use crate::engine::raster::{procesar_imagen, AjustesFoto, Lienzo};
use crate::engine::vector::Trazo;

// Image data attached to a specific layer, with its own position, size and non-destructive adjustments
#[derive(Clone)]
pub struct ImagenCapa {
    pub nombre_archivo: String,
    pub base: Lienzo,
    pub procesada: Lienzo,
    pub handle: Handle,
    pub ajustes: AjustesFoto,
    pub posicion: Point,
    pub tamano_visual: Size,
}

impl ImagenCapa {
    // Creates a layer image fitted into the target rectangle on the canvas
    pub fn nueva(nombre_archivo: String, base: Lienzo, rect: Rectangle, opacidad_capa: f32) -> Self {
        let ajustes = AjustesFoto::default();
        let procesada = procesar_imagen(&base, &ajustes, opacidad_capa);
        let handle = Handle::from_rgba(procesada.ancho, procesada.alto, procesada.pixeles.clone());

        Self {
            nombre_archivo,
            base,
            procesada,
            handle,
            ajustes,
            posicion: rect.position(),
            tamano_visual: rect.size(),
        }
    }

    // Current bounding box of this image in canvas coordinates
    pub fn rectangulo(&self) -> Rectangle {
        Rectangle::new(self.posicion, self.tamano_visual)
    }

    // Recomputes processed RGBA pixels and GPU handle after an edit or adjustment change
    pub fn reprocesar(&mut self, opacidad_capa: f32) {
        self.procesada = procesar_imagen(&self.base, &self.ajustes, opacidad_capa);
        self.handle = Handle::from_rgba(
            self.procesada.ancho,
            self.procesada.alto,
            self.procesada.pixeles.clone(),
        );
    }

    // Maps a canvas point into pixel coordinates inside `base`
    pub fn punto_a_pixel(&self, punto: Point) -> Option<Point> {
        let rect = self.rectangulo();
        if rect.width <= f32::EPSILON || rect.height <= f32::EPSILON {
            return None;
        }
        let px = (punto.x - rect.x) / rect.width * self.base.ancho as f32;
        let py = (punto.y - rect.y) / rect.height * self.base.alto as f32;
        Some(Point::new(px, py))
    }

    // Maps a canvas rectangle into clamped pixel bounds (x0, y0, w, h) inside `base`
    pub fn rect_a_pixeles(&self, seleccion: Rectangle) -> Option<(u32, u32, u32, u32, Rectangle)> {
        let rect = self.rectangulo();
        let x0 = seleccion.x.max(rect.x);
        let y0 = seleccion.y.max(rect.y);
        let x1 = (seleccion.x + seleccion.width).min(rect.x + rect.width);
        let y1 = (seleccion.y + seleccion.height).min(rect.y + rect.height);
        if x1 - x0 < 1.0 || y1 - y0 < 1.0 {
            return None;
        }

        let px0 = ((x0 - rect.x) / rect.width * self.base.ancho as f32)
            .floor()
            .clamp(0.0, self.base.ancho.saturating_sub(1) as f32) as u32;
        let py0 = ((y0 - rect.y) / rect.height * self.base.alto as f32)
            .floor()
            .clamp(0.0, self.base.alto.saturating_sub(1) as f32) as u32;
        let px1 = ((x1 - rect.x) / rect.width * self.base.ancho as f32)
            .ceil()
            .clamp(1.0, self.base.ancho as f32) as u32;
        let py1 = ((y1 - rect.y) / rect.height * self.base.alto as f32)
            .ceil()
            .clamp(1.0, self.base.alto as f32) as u32;

        if px1 <= px0 || py1 <= py0 {
            return None;
        }

        let interseccion = Rectangle::new(Point::new(x0, y0), Size::new(x1 - x0, y1 - y0));
        Some((px0, py0, px1 - px0, py1 - py0, interseccion))
    }
}

// Individual document layer: can contain an image, vector strokes, or both
#[derive(Clone)]
pub struct Capa {
    pub id: usize,
    pub nombre: String,
    pub visible: bool,
    pub bloqueada: bool,
    pub opacidad: f32,
    pub imagen: Option<ImagenCapa>,
    pub trazos: Vec<Trazo>,
}

impl Capa {
    pub fn new(id: usize, nombre: impl Into<String>) -> Self {
        Self {
            id,
            nombre: nombre.into(),
            visible: true,
            bloqueada: false,
            opacidad: 1.0,
            imagen: None,
            trazos: Vec::new(),
        }
    }

    pub fn es_editable(&self) -> bool {
        self.visible && !self.bloqueada
    }

    // Translates both the layer's image and all its strokes by (dx, dy)
    pub fn desplazar(&mut self, dx: f32, dy: f32) {
        if let Some(img) = &mut self.imagen {
            img.posicion.x += dx;
            img.posicion.y += dy;
        }
        for trazo in &mut self.trazos {
            for punto in &mut trazo.puntos {
                punto.x += dx;
                punto.y += dy;
            }
        }
    }
}
