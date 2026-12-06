use std::path::Path;

use iced::widget::canvas::{self, Cache, LineCap, LineJoin, Path as CanvasPath, Stroke};
use iced::{Color, Point, Rectangle, Renderer, Size};
use image::Rgba;

use crate::engine::capa::{Capa, ImagenCapa};
use crate::engine::color::ColorRgb;
use crate::engine::herramienta::{ConfigPincel, Herramienta};
use crate::engine::raster::{
    calcular_rect_foto, AjustesFoto, FiltroFoto, Lienzo, RecorteNormalizado,
};

const MAX_HISTORIAL: usize = 35;
const PASO_INTERPOLACION: f32 = 3.5;

// Continuous vector stroke with color and width
#[derive(Debug, Clone)]
pub struct Trazo {
    pub puntos: Vec<Point>,
    pub color: Color,
    pub grosor: f32,
}

#[derive(Clone)]
struct InstantaneaDocumento {
    capas: Vec<Capa>,
    capa_activa: usize,
}

// Unified layered document holding photo layers, vector strokes, selection and undo history
pub struct DocumentoVectorial {
    capas: Vec<Capa>,
    capa_activa: usize,
    siguiente_id_capa: usize,
    historial: Vec<InstantaneaDocumento>,
    edicion_guardada: bool,
    ultimo_punto_arrastre: Option<Point>,
    pub seleccion: Option<Rectangle>,
    pub recorte_activo: Option<RecorteNormalizado>,
    pub ultimo_mensaje: Option<String>,
    cache: Cache,
}

impl Default for DocumentoVectorial {
    fn default() -> Self {
        Self {
            capas: vec![Capa::new(1, "Layer 1")],
            capa_activa: 0,
            siguiente_id_capa: 2,
            historial: Vec::new(),
            edicion_guardada: false,
            ultimo_punto_arrastre: None,
            seleccion: None,
            recorte_activo: None,
            ultimo_mensaje: None,
            cache: Cache::default(),
        }
    }
}

impl DocumentoVectorial {
    // Starts Brush, Eraser, Move, or Fill action on the active layer
    pub fn iniciar_accion(&mut self, posicion: Point, config: &ConfigPincel) -> bool {
        if !self.capa_actual().es_editable() {
            self.ultimo_mensaje = Some("Active layer is hidden or locked".to_string());
            return false;
        }

        match config.herramienta {
            Herramienta::Dibujar => {
                self.guardar_instantanea();
                let color = config.color_con_opacidad();
                let grosor = config.grosor_pincel;
                self.capa_actual_mut().trazos.push(Trazo {
                    puntos: vec![posicion],
                    color,
                    grosor,
                });
                self.cache.clear();
                true
            }
            Herramienta::Borrar => {
                self.edicion_guardada = false;
                self.ultimo_punto_arrastre = Some(posicion);
                self.borrar_en_segmento(posicion, posicion, config.radio_borrador);
                true
            }
            Herramienta::Mover => {
                self.edicion_guardada = false;
                self.ultimo_punto_arrastre = Some(posicion);
                true
            }
            Herramienta::Rellenar => self.aplicar_relleno_en(posicion, config),
            Herramienta::Seleccionar | Herramienta::Cuentagotas | Herramienta::Recortar => false,
        }
    }

    // Continues active drag for Brush, Eraser or Move tool
    pub fn continuar_accion(&mut self, posicion: Point, config: &ConfigPincel) {
        if !self.capa_actual().es_editable() {
            return;
        }

        match config.herramienta {
            Herramienta::Dibujar => {
                if let Some(trazo) = self.capa_actual_mut().trazos.last_mut() {
                    if let Some(&ultimo) = trazo.puntos.last() {
                        agregar_puntos_interpolados(&mut trazo.puntos, ultimo, posicion);
                    } else {
                        trazo.puntos.push(posicion);
                    }
                    self.cache.clear();
                }
            }
            Herramienta::Borrar => {
                let desde = self.ultimo_punto_arrastre.unwrap_or(posicion);
                self.ultimo_punto_arrastre = Some(posicion);
                self.borrar_en_segmento(desde, posicion, config.radio_borrador);
            }
            Herramienta::Mover => {
                if let Some(previo) = self.ultimo_punto_arrastre {
                    let dx = posicion.x - previo.x;
                    let dy = posicion.y - previo.y;
                    if dx.abs() > 0.1 || dy.abs() > 0.1 {
                        if !self.edicion_guardada {
                            self.guardar_instantanea();
                            self.edicion_guardada = true;
                        }
                        self.capa_actual_mut().desplazar(dx, dy);
                        self.ultimo_punto_arrastre = Some(posicion);
                        self.cache.clear();
                    }
                }
            }
            _ => {}
        }
    }

    pub fn finalizar_accion(&mut self) {
        self.edicion_guardada = false;
        self.ultimo_punto_arrastre = None;
    }

    // Samples visible pixel, stroke or background color under cursor (Eyedropper tool)
    pub fn muestrear_color(&self, posicion: Point, fondo: Color) -> ColorRgb {
        for capa in self.capas.iter().rev() {
            if !capa.visible || capa.opacidad <= 0.01 {
                continue;
            }

            // Check vector strokes on this layer first (strokes sit above the layer's image)
            for trazo in capa.trazos.iter().rev() {
                let umbral = (trazo.grosor * 0.6).max(4.0);
                let u2 = umbral * umbral;
                if trazo.puntos.len() == 1 {
                    let p = trazo.puntos[0];
                    let dx = posicion.x - p.x;
                    let dy = posicion.y - p.y;
                    if dx * dx + dy * dy <= u2 {
                        return ColorRgb::new(
                            (trazo.color.r * 255.0).round() as u8,
                            (trazo.color.g * 255.0).round() as u8,
                            (trazo.color.b * 255.0).round() as u8,
                        );
                    }
                } else {
                    for par in trazo.puntos.windows(2) {
                        if distancia_cuadrada_punto_a_segmento(posicion, par[0], par[1]) <= u2 {
                            return ColorRgb::new(
                                (trazo.color.r * 255.0).round() as u8,
                                (trazo.color.g * 255.0).round() as u8,
                                (trazo.color.b * 255.0).round() as u8,
                            );
                        }
                    }
                }
            }

            // Check raster pixels on this layer
            if let Some(img) = &capa.imagen
                && img.rectangulo().contains(posicion)
                && let Some(p_px) = img.punto_a_pixel(posicion)
                && let Some(px) = img
                    .procesada
                    .obtener_pixel(p_px.x.floor().max(0.0) as u32, p_px.y.floor().max(0.0) as u32)
                && px[3] > 12
            {
                return ColorRgb::new(px[0], px[1], px[2]);
            }
        }

        ColorRgb::new(
            (fondo.r * 255.0).round() as u8,
            (fondo.g * 255.0).round() as u8,
            (fondo.b * 255.0).round() as u8,
        )
    }

    // Opens a photo from disk as a brand new layer above the active layer
    pub fn cargar_foto_en_nueva_capa(
        &mut self,
        ruta: &Path,
        tamano_lienzo: Size,
    ) -> Result<(), String> {
        let base = Lienzo::desde_archivo(ruta)?;
        let nombre = ruta
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Image")
            .to_string();

        let rect = calcular_rect_foto(
            Rectangle::new(Point::ORIGIN, tamano_lienzo),
            base.ancho,
            base.alto,
        );

        self.guardar_instantanea();
        let id = self.siguiente_id_capa;
        self.siguiente_id_capa += 1;

        let mut nueva_capa = Capa::new(id, nombre.clone());
        nueva_capa.imagen = Some(ImagenCapa::nueva(nombre, base, rect, nueva_capa.opacidad));

        let indice_destino = (self.capa_activa + 1).min(self.capas.len());
        self.capas.insert(indice_destino, nueva_capa);
        self.capa_activa = indice_destino;
        self.recorte_activo = None;
        self.ultimo_mensaje = Some("Image opened as new layer".to_string());
        self.cache.clear();
        Ok(())
    }

    // Places a photo directly into the currently selected existing layer
    pub fn colocar_foto_en_capa_activa(
        &mut self,
        ruta: &Path,
        tamano_lienzo: Size,
    ) -> Result<(), String> {
        if !self.capa_actual().es_editable() {
            return Err("Active layer is hidden or locked".to_string());
        }
        let base = Lienzo::desde_archivo(ruta)?;
        let nombre = ruta
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Image")
            .to_string();

        let rect = calcular_rect_foto(
            Rectangle::new(Point::ORIGIN, tamano_lienzo),
            base.ancho,
            base.alto,
        );

        self.guardar_instantanea();
        let opacidad = self.capa_actual().opacidad;
        self.capa_actual_mut().imagen = Some(ImagenCapa::nueva(nombre, base, rect, opacidad));
        self.recorte_activo = None;
        self.ultimo_mensaje = Some("Image placed in active layer".to_string());
        self.cache.clear();
        Ok(())
    }

    // Moves the active layer's photo to another existing layer (compositing if target already has one)
    pub fn mover_imagen_a_capa(&mut self, indice_destino: usize) -> bool {
        if indice_destino >= self.capas.len() || indice_destino == self.capa_activa {
            return false;
        }
        if self.capas[self.capa_activa].imagen.is_none() || !self.capas[indice_destino].es_editable() {
            return false;
        }

        self.guardar_instantanea();
        let Some(mut img_origen) = self.capas[self.capa_activa].imagen.take() else {
            return false;
        };

        let opacidad_destino = self.capas[indice_destino].opacidad;
        img_origen.reprocesar(opacidad_destino);

        // If target layer already holds an image, composite into a combined raster image; else assign directly
        if let Some(img_destino) = &mut self.capas[indice_destino].imagen {
            let r_dst = img_destino.rectangulo();
            let r_src = img_origen.rectangulo();
            let rel = Rectangle::new(
                Point::new(
                    (r_src.x - r_dst.x) / r_dst.width.max(1.0) * img_destino.base.ancho as f32,
                    (r_src.y - r_dst.y) / r_dst.height.max(1.0) * img_destino.base.alto as f32,
                ),
                Size::new(
                    r_src.width / r_dst.width.max(1.0) * img_destino.base.ancho as f32,
                    r_src.height / r_dst.height.max(1.0) * img_destino.base.alto as f32,
                ),
            );
            img_destino.base.componer_escalado(&img_origen.procesada, rel);
            img_destino.reprocesar(opacidad_destino);
        } else {
            self.capas[indice_destino].imagen = Some(img_origen);
        }

        let nombre_destino = self.capas[indice_destino].nombre.clone();
        self.capa_activa = indice_destino;
        self.recorte_activo = None;
        self.ultimo_mensaje = Some(format!("Image moved to {nombre_destino}"));
        self.cache.clear();
        true
    }

    // Removes the photo attached to the active layer (keeps the layer and its strokes)
    pub fn quitar_imagen_capa_activa(&mut self) {
        if !self.capa_actual().es_editable() || self.capa_actual().imagen.is_none() {
            return;
        }
        self.guardar_instantanea();
        self.capa_actual_mut().imagen = None;
        self.recorte_activo = None;
        self.ultimo_mensaje = Some("Image removed from layer".to_string());
        self.cache.clear();
    }

    // Merges active layer down into the layer immediately below it
    pub fn fusionar_hacia_abajo(&mut self) -> bool {
        if self.capa_activa == 0 {
            return false;
        }
        let abajo = self.capa_activa - 1;
        if !self.capas[abajo].es_editable() {
            return false;
        }

        self.guardar_instantanea();
        let superior = self.capas.remove(self.capa_activa);
        let opacidad_abajo = self.capas[abajo].opacidad;

        if let Some(mut img_sup) = superior.imagen {
            img_sup.reprocesar(superior.opacidad);
            if let Some(img_inf) = &mut self.capas[abajo].imagen {
                let r_dst = img_inf.rectangulo();
                let r_src = img_sup.rectangulo();
                let rel = Rectangle::new(
                    Point::new(
                        (r_src.x - r_dst.x) / r_dst.width.max(1.0) * img_inf.base.ancho as f32,
                        (r_src.y - r_dst.y) / r_dst.height.max(1.0) * img_inf.base.alto as f32,
                    ),
                    Size::new(
                        r_src.width / r_dst.width.max(1.0) * img_inf.base.ancho as f32,
                        r_src.height / r_dst.height.max(1.0) * img_inf.base.alto as f32,
                    ),
                );
                img_inf.base.componer_escalado(&img_sup.procesada, rel);
                img_inf.reprocesar(opacidad_abajo);
            } else {
                img_sup.reprocesar(opacidad_abajo);
                self.capas[abajo].imagen = Some(img_sup);
            }
        }

        for mut trazo in superior.trazos {
            trazo.color.a = (trazo.color.a * superior.opacidad).clamp(0.0, 1.0);
            self.capas[abajo].trazos.push(trazo);
        }

        self.capa_activa = abajo;
        self.recorte_activo = None;
        self.ultimo_mensaje = Some("Layer merged down".to_string());
        self.cache.clear();
        true
    }

    // Selection actions: delete pixels and strokes inside the active marquee selection
    pub fn eliminar_seleccion(&mut self) -> bool {
        let Some(sel) = self.seleccion else {
            return false;
        };
        if !self.capa_actual().es_editable() {
            return false;
        }

        let opacidad = self.capa_actual().opacidad;
        let mut copia_capa = self.capa_actual().clone();
        let mut cambio = false;

        if let Some(img) = &mut copia_capa.imagen
            && let Some((x0, y0, w, h, _)) = img.rect_a_pixeles(sel)
            && img.base.borrar_rectangulo(x0, y0, w, h)
        {
            img.reprocesar(opacidad);
            cambio = true;
        }

        let (trazos_filtrados, cambio_trazos) = filtrar_trazos_fuera_rect(&copia_capa.trazos, sel);
        if cambio_trazos {
            copia_capa.trazos = trazos_filtrados;
            cambio = true;
        }

        if cambio {
            self.guardar_instantanea();
            *self.capa_actual_mut() = copia_capa;
            self.ultimo_mensaje = Some("Selection cleared".to_string());
            self.cache.clear();
        }
        cambio
    }

    // Copies (or cuts) the selected part of the active layer into a brand new layer (Photoshop Ctrl+J / Ctrl+Shift+J)
    pub fn copiar_seleccion_a_nueva_capa(&mut self, cortar: bool) -> bool {
        let Some(sel) = self.seleccion else {
            return false;
        };
        if sel.width < 2.0 || sel.height < 2.0 {
            return false;
        }
        if cortar && !self.capa_actual().es_editable() {
            return false;
        }

        let origen = self.capa_actual().clone();
        let nueva_imagen = origen.imagen.as_ref().and_then(|img| {
            let (x0, y0, w, h, interseccion) = img.rect_a_pixeles(sel)?;
            let recorte = img.base.recortar(x0, y0, w, h)?;
            let mut copia_img = ImagenCapa::nueva(
                format!("{} (selection)", img.nombre_archivo),
                recorte,
                interseccion,
                origen.opacidad,
            );
            copia_img.ajustes = img.ajustes.clone();
            copia_img.reprocesar(origen.opacidad);
            Some(copia_img)
        });

        let trazos_dentro = extraer_trazos_en_rect(&origen.trazos, sel);
        if nueva_imagen.is_none() && trazos_dentro.is_empty() {
            self.ultimo_mensaje = Some("Nothing to copy in selection".to_string());
            return false;
        }

        self.guardar_instantanea();

        if cortar {
            let opacidad = self.capa_actual().opacidad;
            if let Some(img) = &mut self.capa_actual_mut().imagen
                && let Some((x0, y0, w, h, _)) = img.rect_a_pixeles(sel)
            {
                img.base.borrar_rectangulo(x0, y0, w, h);
                img.reprocesar(opacidad);
            }
            let (restantes, _) = filtrar_trazos_fuera_rect(&self.capa_actual().trazos, sel);
            self.capa_actual_mut().trazos = restantes;
        }

        let id = self.siguiente_id_capa;
        self.siguiente_id_capa += 1;
        let etiqueta = if cortar {
            format!("Cut Layer {id}")
        } else {
            format!("Copy Layer {id}")
        };
        let mut nueva = Capa::new(id, etiqueta);
        nueva.opacidad = origen.opacidad;
        nueva.imagen = nueva_imagen;
        nueva.trazos = trazos_dentro;

        let pos = (self.capa_activa + 1).min(self.capas.len());
        self.capas.insert(pos, nueva);
        self.capa_activa = pos;
        self.seleccion = None;
        self.ultimo_mensaje = Some(if cortar {
            "Selection cut to new layer".to_string()
        } else {
            "Selection copied to new layer".to_string()
        });
        self.cache.clear();
        true
    }

    // Fills the active selection with the current foreground color (creates a raster block if layer has no image)
    pub fn rellenar_seleccion(&mut self, config: &ConfigPincel) -> bool {
        let Some(sel) = self.seleccion else {
            return false;
        };
        if sel.width < 2.0 || sel.height < 2.0 || !self.capa_actual().es_editable() {
            return false;
        }

        let color = config.color_con_opacidad();
        let color_px = Rgba([
            (color.r * 255.0).round() as u8,
            (color.g * 255.0).round() as u8,
            (color.b * 255.0).round() as u8,
            (color.a * 255.0).round() as u8,
        ]);

        self.guardar_instantanea();
        let opacidad = self.capa_actual().opacidad;

        if let Some(img) = &mut self.capa_actual_mut().imagen {
            if let Some((x0, y0, w, h, _)) = img.rect_a_pixeles(sel) {
                img.base.rellenar_rectangulo(x0, y0, w, h, color_px);
                img.reprocesar(opacidad);
                self.ultimo_mensaje = Some("Selection filled".to_string());
                self.cache.clear();
                return true;
            }
        }

        // Layer has no image (or selection is outside existing image): create a new filled raster block
        let w = sel.width.round().clamp(2.0, 2048.0) as u32;
        let h = sel.height.round().clamp(2.0, 2048.0) as u32;
        let lienzo = Lienzo::con_fondo(w, h, color);
        let img = ImagenCapa::nueva("Fill".to_string(), lienzo, sel, opacidad);
        if self.capa_actual().imagen.is_none() {
            self.capa_actual_mut().imagen = Some(img);
        } else {
            let id = self.siguiente_id_capa;
            self.siguiente_id_capa += 1;
            let mut capa = Capa::new(id, format!("Fill {id}"));
            capa.imagen = Some(img);
            let pos = (self.capa_activa + 1).min(self.capas.len());
            self.capas.insert(pos, capa);
            self.capa_activa = pos;
        }
        self.ultimo_mensaje = Some("Selection filled".to_string());
        self.cache.clear();
        true
    }

    // Crops the active layer's image directly to the current marquee selection
    pub fn recortar_a_seleccion(&mut self) -> bool {
        let Some(sel) = self.seleccion else {
            return false;
        };
        if !self.capa_actual().es_editable() {
            return false;
        }
        let Some(img) = &self.capa_actual().imagen else {
            return false;
        };
        let Some((x0, y0, w, h, interseccion)) = img.rect_a_pixeles(sel) else {
            return false;
        };
        let Some(recortado) = img.base.recortar(x0, y0, w, h) else {
            return false;
        };

        self.guardar_instantanea();
        let opacidad = self.capa_actual().opacidad;
        if let Some(img_mut) = &mut self.capa_actual_mut().imagen {
            img_mut.base = recortado;
            img_mut.posicion = interseccion.position();
            img_mut.tamano_visual = interseccion.size();
            img_mut.reprocesar(opacidad);
        }
        self.seleccion = None;
        self.ultimo_mensaje = Some("Image cropped to selection".to_string());
        self.cache.clear();
        true
    }

    // Paint Bucket click: fills selection if inside it, or runs contiguous flood-fill on active image layer
    fn aplicar_relleno_en(&mut self, posicion: Point, config: &ConfigPincel) -> bool {
        if let Some(sel) = self.seleccion
            && sel.contains(posicion)
        {
            return self.rellenar_seleccion(config);
        }

        let opacidad = self.capa_actual().opacidad;
        let Some(img) = &self.capa_actual().imagen else {
            self.ultimo_mensaje =
                Some("Select a region or an image layer to use Fill".to_string());
            return false;
        };
        if !img.rectangulo().contains(posicion) {
            return false;
        }
        let Some(p_px) = img.punto_a_pixel(posicion) else {
            return false;
        };

        let color = config.color_con_opacidad();
        let color_px = Rgba([
            (color.r * 255.0).round() as u8,
            (color.g * 255.0).round() as u8,
            (color.b * 255.0).round() as u8,
            (color.a * 255.0).round() as u8,
        ]);

        let mut base_copia = img.base.clone();
        let cambio = base_copia.relleno_inundacion(
            p_px.x.floor().max(0.0) as u32,
            p_px.y.floor().max(0.0) as u32,
            color_px,
            28,
        );

        if cambio {
            self.guardar_instantanea();
            if let Some(img_mut) = &mut self.capa_actual_mut().imagen {
                img_mut.base = base_copia;
                img_mut.reprocesar(opacidad);
            }
            self.cache.clear();
        }
        cambio
    }

    // Active layer photo adjustments & transforms
    pub fn imagen_activa(&self) -> Option<&ImagenCapa> {
        self.capa_actual().imagen.as_ref()
    }

    pub fn actualizar_ajustes_imagen(&mut self, editar: impl FnOnce(&mut AjustesFoto)) {
        let opacidad = self.capa_actual().opacidad;
        if let Some(img) = &mut self.capa_actual_mut().imagen {
            editar(&mut img.ajustes);
            img.reprocesar(opacidad);
            self.cache.clear();
        }
    }

    pub fn restablecer_ajustes_imagen(&mut self) {
        self.actualizar_ajustes_imagen(|aj| *aj = AjustesFoto::default());
    }

    pub fn cambiar_filtro_imagen(&mut self, filtro: FiltroFoto) {
        self.actualizar_ajustes_imagen(|aj| aj.filtro = filtro);
    }

    pub fn rotar_imagen_derecha(&mut self) {
        self.transformar_imagen_activa(true, |l| Some(l.rotar_90_derecha()));
    }

    pub fn rotar_imagen_izquierda(&mut self) {
        self.transformar_imagen_activa(true, |l| Some(l.rotar_90_izquierda()));
    }

    pub fn voltear_imagen_horizontal(&mut self) {
        self.transformar_imagen_activa(false, |l| Some(l.voltear_horizontal()));
    }

    pub fn voltear_imagen_vertical(&mut self) {
        self.transformar_imagen_activa(false, |l| Some(l.voltear_vertical()));
    }

    pub fn aplicar_recorte_activo(&mut self) -> bool {
        let Some(recorte) = self.recorte_activo else {
            return false;
        };
        if !recorte.es_valido() || !self.capa_actual().es_editable() {
            return false;
        }
        let (rx, ry, rw, rh) = recorte.rect_ordenado();

        let Some(img) = &self.capa_actual().imagen else {
            return false;
        };
        let x0 = (rx * img.base.ancho as f32).round() as u32;
        let y0 = (ry * img.base.alto as f32).round() as u32;
        let w = (rw * img.base.ancho as f32).round().max(2.0) as u32;
        let h = (rh * img.base.alto as f32).round().max(2.0) as u32;
        let Some(nuevo_base) = img.base.recortar(x0, y0, w, h) else {
            return false;
        };

        let rect_anterior = img.rectangulo();
        let nueva_pos = Point::new(
            rect_anterior.x + rx * rect_anterior.width,
            rect_anterior.y + ry * rect_anterior.height,
        );
        let nuevo_tam = Size::new(rw * rect_anterior.width, rh * rect_anterior.height);

        self.guardar_instantanea();
        let opacidad = self.capa_actual().opacidad;
        if let Some(img_mut) = &mut self.capa_actual_mut().imagen {
            img_mut.base = nuevo_base;
            img_mut.posicion = nueva_pos;
            img_mut.tamano_visual = nuevo_tam;
            img_mut.reprocesar(opacidad);
        }
        self.recorte_activo = None;
        self.ultimo_mensaje = Some("Crop applied".to_string());
        self.cache.clear();
        true
    }

    fn transformar_imagen_activa(
        &mut self,
        intercambiar_lados: bool,
        f: impl FnOnce(&Lienzo) -> Option<Lienzo>,
    ) {
        if !self.capa_actual().es_editable() {
            return;
        }
        let Some(img) = &self.capa_actual().imagen else {
            return;
        };
        let Some(nuevo_base) = f(&img.base) else {
            return;
        };

        self.guardar_instantanea();
        let opacidad = self.capa_actual().opacidad;
        if let Some(img_mut) = &mut self.capa_actual_mut().imagen {
            if intercambiar_lados {
                let centro = Point::new(
                    img_mut.posicion.x + img_mut.tamano_visual.width * 0.5,
                    img_mut.posicion.y + img_mut.tamano_visual.height * 0.5,
                );
                let nuevo_tam = Size::new(img_mut.tamano_visual.height, img_mut.tamano_visual.width);
                img_mut.tamano_visual = nuevo_tam;
                img_mut.posicion = Point::new(
                    centro.x - nuevo_tam.width * 0.5,
                    centro.y - nuevo_tam.height * 0.5,
                );
            }
            img_mut.base = nuevo_base;
            img_mut.reprocesar(opacidad);
        }
        self.recorte_activo = None;
        self.cache.clear();
    }

    // Undo and layer management
    pub fn deshacer(&mut self) -> bool {
        if let Some(anterior) = self.historial.pop() {
            self.capas = anterior.capas;
            self.capa_activa = anterior.capa_activa.min(self.capas.len().saturating_sub(1));
            self.recorte_activo = None;
            self.cache.clear();
            true
        } else {
            false
        }
    }

    pub fn limpiar_capa_activa(&mut self) {
        if !self.capa_actual().es_editable() {
            return;
        }
        if self.capa_actual().trazos.is_empty() && self.capa_actual().imagen.is_none() {
            return;
        }
        self.guardar_instantanea();
        self.capa_actual_mut().trazos.clear();
        self.capa_actual_mut().imagen = None;
        self.recorte_activo = None;
        self.cache.clear();
    }

    pub fn agregar_capa(&mut self) {
        self.guardar_instantanea();
        let id = self.siguiente_id_capa;
        self.siguiente_id_capa += 1;
        let posicion = (self.capa_activa + 1).min(self.capas.len());
        self.capas
            .insert(posicion, Capa::new(id, format!("Layer {id}")));
        self.capa_activa = posicion;
        self.recorte_activo = None;
        self.cache.clear();
    }

    pub fn duplicar_capa_activa(&mut self) {
        self.guardar_instantanea();
        let id = self.siguiente_id_capa;
        self.siguiente_id_capa += 1;

        let mut copia = self.capa_actual().clone();
        copia.id = id;
        copia.nombre = format!("{} copy", copia.nombre);

        let posicion = (self.capa_activa + 1).min(self.capas.len());
        self.capas.insert(posicion, copia);
        self.capa_activa = posicion;
        self.cache.clear();
    }

    pub fn eliminar_capa_activa(&mut self) {
        if self.capas.len() <= 1 {
            return;
        }
        self.guardar_instantanea();
        self.capas.remove(self.capa_activa);
        if self.capa_activa >= self.capas.len() {
            self.capa_activa = self.capas.len() - 1;
        }
        self.recorte_activo = None;
        self.cache.clear();
    }

    pub fn seleccionar_capa(&mut self, indice: usize) {
        if indice < self.capas.len() {
            self.capa_activa = indice;
            self.recorte_activo = None;
        }
    }

    pub fn alternar_visibilidad(&mut self, indice: usize) {
        if let Some(capa) = self.capas.get_mut(indice) {
            capa.visible = !capa.visible;
            self.cache.clear();
        }
    }

    pub fn alternar_bloqueo(&mut self, indice: usize) {
        if let Some(capa) = self.capas.get_mut(indice) {
            capa.bloqueada = !capa.bloqueada;
        }
    }

    pub fn subir_capa_activa(&mut self) {
        if self.capa_activa + 1 >= self.capas.len() {
            return;
        }
        self.guardar_instantanea();
        self.capas.swap(self.capa_activa, self.capa_activa + 1);
        self.capa_activa += 1;
        self.cache.clear();
    }

    pub fn bajar_capa_activa(&mut self) {
        if self.capa_activa == 0 {
            return;
        }
        self.guardar_instantanea();
        self.capas.swap(self.capa_activa, self.capa_activa - 1);
        self.capa_activa -= 1;
        self.cache.clear();
    }

    pub fn establecer_opacidad_capa_activa(&mut self, opacidad: f32) {
        let clamped = opacidad.clamp(0.0, 1.0);
        let capa = self.capa_actual_mut();
        capa.opacidad = clamped;
        if let Some(img) = &mut capa.imagen {
            img.reprocesar(clamped);
        }
        self.cache.clear();
    }

    pub fn renombrar_capa_activa(&mut self, nombre: String) {
        self.capa_actual_mut().nombre = nombre;
    }

    pub fn capas(&self) -> &[Capa] {
        &self.capas
    }

    pub fn indice_capa_activa(&self) -> usize {
        self.capa_activa
    }

    pub fn capa_actual(&self) -> &Capa {
        &self.capas[self.capa_activa]
    }

    fn capa_actual_mut(&mut self) -> &mut Capa {
        &mut self.capas[self.capa_activa]
    }

    pub fn puede_deshacer(&self) -> bool {
        !self.historial.is_empty()
    }

    pub fn capa_activa_tiene_contenido(&self) -> bool {
        !self.capa_actual().trazos.is_empty() || self.capa_actual().imagen.is_some()
    }

    pub fn cantidad_trazos(&self) -> usize {
        self.capas.iter().map(|c| c.trazos.len()).sum()
    }

    pub fn cantidad_puntos(&self) -> usize {
        self.capas
            .iter()
            .flat_map(|c| c.trazos.iter())
            .map(|t| t.puntos.len())
            .sum()
    }

    pub fn cantidad_imagenes(&self) -> usize {
        self.capas.iter().filter(|c| c.imagen.is_some()).count()
    }

    pub fn limpiar_cache(&self) {
        self.cache.clear();
    }

    // Renders all visible layers in bottom-to-top z-order (each layer's image then its strokes)
    pub fn dibujar_capas(&self, renderer: &Renderer, size: Size) -> canvas::Geometry {
        self.cache.draw(renderer, size, |frame| {
            for capa in &self.capas {
                if !capa.visible || capa.opacidad <= 0.001 {
                    continue;
                }

                if let Some(img) = &capa.imagen {
                    frame.draw_image(img.rectangulo(), &img.handle);
                }

                for trazo in &capa.trazos {
                    let color_final = Color {
                        a: (trazo.color.a * capa.opacidad).clamp(0.0, 1.0),
                        ..trazo.color
                    };

                    if trazo.puntos.len() == 1 {
                        let punto =
                            CanvasPath::circle(trazo.puntos[0], (trazo.grosor * 0.5).max(0.75));
                        frame.fill(&punto, color_final);
                    } else if let Some((primero, resto)) = trazo.puntos.split_first() {
                        let path = CanvasPath::new(|builder| {
                            builder.move_to(*primero);
                            for punto in resto {
                                builder.line_to(*punto);
                            }
                        });

                        frame.stroke(
                            &path,
                            Stroke::default()
                                .with_color(color_final)
                                .with_width(trazo.grosor)
                                .with_line_cap(LineCap::Round)
                                .with_line_join(LineJoin::Round),
                        );
                    }
                }
            }
        })
    }

    fn guardar_instantanea(&mut self) {
        if self.historial.len() >= MAX_HISTORIAL {
            self.historial.remove(0);
        }
        self.historial.push(InstantaneaDocumento {
            capas: self.capas.clone(),
            capa_activa: self.capa_activa,
        });
    }

    // Erases both vector strokes and raster pixels on the active layer
    fn borrar_en_segmento(&mut self, desde: Point, hasta: Point, radio: f32) {
        let mut hubo_cambios = false;
        let opacidad = self.capa_actual().opacidad;

        // 1. Erase vector strokes on active layer
        let trazos_actuales = &self.capas[self.capa_activa].trazos;
        let mut nuevos_trazos = Vec::with_capacity(trazos_actuales.len());
        let mut cambio_trazos = false;

        for trazo in trazos_actuales {
            let umbral = radio + trazo.grosor * 0.35;
            let umbral_cuadrado = umbral * umbral;

            let mut segmento_actual: Vec<Point> = Vec::new();
            let mut trazo_modificado = false;

            for &punto in &trazo.puntos {
                if distancia_cuadrada_punto_a_segmento(punto, desde, hasta) <= umbral_cuadrado {
                    trazo_modificado = true;
                    if !segmento_actual.is_empty() {
                        nuevos_trazos.push(Trazo {
                            puntos: std::mem::take(&mut segmento_actual),
                            color: trazo.color,
                            grosor: trazo.grosor,
                        });
                    }
                } else {
                    segmento_actual.push(punto);
                }
            }

            if trazo_modificado {
                cambio_trazos = true;
                if !segmento_actual.is_empty() {
                    nuevos_trazos.push(Trazo {
                        puntos: segmento_actual,
                        color: trazo.color,
                        grosor: trazo.grosor,
                    });
                }
            } else {
                nuevos_trazos.push(trazo.clone());
            }
        }

        // 2. Erase raster pixels on active layer's image (if present)
        let mut imagen_borrada: Option<Lienzo> = None;
        if let Some(img) = &self.capas[self.capa_activa].imagen
            && let (Some(pa), Some(pb)) = (img.punto_a_pixel(desde), img.punto_a_pixel(hasta))
        {
            let escala_x = img.base.ancho as f32 / img.tamano_visual.width.max(1.0);
            let escala_y = img.base.alto as f32 / img.tamano_visual.height.max(1.0);
            let radio_px = radio * (escala_x + escala_y) * 0.5;
            let mut base_copia = img.base.clone();
            if base_copia.borrar_segmento(pa, pb, radio_px) {
                imagen_borrada = Some(base_copia);
            }
        }

        if cambio_trazos || imagen_borrada.is_some() {
            hubo_cambios = true;
            if !self.edicion_guardada {
                self.guardar_instantanea();
                self.edicion_guardada = true;
            }
            if cambio_trazos {
                self.capa_actual_mut().trazos = nuevos_trazos;
            }
            if let Some(nuevo_base) = imagen_borrada
                && let Some(img_mut) = &mut self.capa_actual_mut().imagen
            {
                img_mut.base = nuevo_base;
                img_mut.reprocesar(opacidad);
            }
        }

        if hubo_cambios {
            self.cache.clear();
        }
    }
}

fn filtrar_trazos_fuera_rect(trazos: &[Trazo], rect: Rectangle) -> (Vec<Trazo>, bool) {
    let mut salida = Vec::with_capacity(trazos.len());
    let mut cambio = false;

    for trazo in trazos {
        let mut segmento = Vec::new();
        let mut modificado = false;
        for &p in &trazo.puntos {
            if rect.contains(p) {
                modificado = true;
                if !segmento.is_empty() {
                    salida.push(Trazo {
                        puntos: std::mem::take(&mut segmento),
                        color: trazo.color,
                        grosor: trazo.grosor,
                    });
                }
            } else {
                segmento.push(p);
            }
        }
        if modificado {
            cambio = true;
            if !segmento.is_empty() {
                salida.push(Trazo {
                    puntos: segmento,
                    color: trazo.color,
                    grosor: trazo.grosor,
                });
            }
        } else {
            salida.push(trazo.clone());
        }
    }
    (salida, cambio)
}

fn extraer_trazos_en_rect(trazos: &[Trazo], rect: Rectangle) -> Vec<Trazo> {
    let mut salida = Vec::new();
    for trazo in trazos {
        let mut segmento = Vec::new();
        for &p in &trazo.puntos {
            if rect.contains(p) {
                segmento.push(p);
            } else if !segmento.is_empty() {
                salida.push(Trazo {
                    puntos: std::mem::take(&mut segmento),
                    color: trazo.color,
                    grosor: trazo.grosor,
                });
            }
        }
        if !segmento.is_empty() {
            salida.push(Trazo {
                puntos: segmento,
                color: trazo.color,
                grosor: trazo.grosor,
            });
        }
    }
    salida
}

fn agregar_puntos_interpolados(destino: &mut Vec<Point>, desde: Point, hasta: Point) {
    let dx = hasta.x - desde.x;
    let dy = hasta.y - desde.y;
    let distancia = (dx * dx + dy * dy).sqrt();

    if distancia < 0.75 {
        return;
    }

    if distancia <= PASO_INTERPOLACION {
        destino.push(hasta);
        return;
    }

    let pasos = (distancia / PASO_INTERPOLACION).ceil() as usize;
    for i in 1..=pasos {
        let t = i as f32 / pasos as f32;
        destino.push(Point::new(desde.x + dx * t, desde.y + dy * t));
    }
}

fn distancia_cuadrada_punto_a_segmento(p: Point, a: Point, b: Point) -> f32 {
    let abx = b.x - a.x;
    let aby = b.y - a.y;
    let longitud_cuadrada = abx * abx + aby * aby;

    if longitud_cuadrada <= f32::EPSILON {
        let dx = p.x - a.x;
        let dy = p.y - a.y;
        return dx * dx + dy * dy;
    }

    let t = (((p.x - a.x) * abx + (p.y - a.y) * aby) / longitud_cuadrada).clamp(0.0, 1.0);
    let proy_x = a.x + t * abx;
    let proy_y = a.y + t * aby;
    let dx = p.x - proy_x;
    let dy = p.y - proy_y;
    dx * dx + dy * dy
}
