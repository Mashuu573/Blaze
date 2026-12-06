use iced::widget::canvas::{self, LineDash, Path, Stroke};
use iced::widget::{column, container, row, rule, space, text, Canvas};
use iced::{mouse, Center, Color, Element, Fill, Point, Rectangle, Renderer, Size, Theme};

use crate::app::Message;
use crate::engine::herramienta::{ConfigPincel, Herramienta};
use crate::engine::vector::DocumentoVectorial;
use crate::ui::tema;

const PASO_CUADRICULA: f32 = 28.0;

// Dockable Canvas panel rendering all layers, marquee selection, crop overlay and tool cursors
pub fn vista<'a>(
    documento: &'a DocumentoVectorial,
    config: &'a ConfigPincel,
) -> Element<'a, Message> {
    let lienzo_widget = Canvas::new(ProgramaLienzo { documento, config })
        .width(Fill)
        .height(Fill);

    let capa_actual = documento.capa_actual();
    let aviso_capa = if !capa_actual.visible {
        " (hidden)"
    } else if capa_actual.bloqueada {
        " (locked)"
    } else {
        ""
    };

    let texto_herramienta = match config.herramienta {
        Herramienta::Mover => "Move · Drag active layer".to_string(),
        Herramienta::Seleccionar => "Select · Drag to select area".to_string(),
        Herramienta::Rellenar => "Fill · Click image or selection".to_string(),
        Herramienta::Cuentagotas => "Eyedropper · Click to sample color".to_string(),
        Herramienta::Recortar => "Crop · Drag over layer image (Enter applies)".to_string(),
        _ => format!(
            "{} · {:.0} px",
            config.herramienta.nombre(),
            config.tamano_activo()
        ),
    };

    let info_derecha = if let Some(sel) = documento.seleccion {
        format!(
            "Sel {:.0}×{:.0}  ·  {}",
            sel.width,
            sel.height,
            config.color.rgb.a_hex()
        )
    } else if let Some(img) = &capa_actual.imagen {
        format!(
            "{} ({}×{})  ·  {}",
            img.nombre_archivo,
            img.base.ancho,
            img.base.alto,
            config.color.rgb.a_hex()
        )
    } else {
        config.color.rgb.a_hex()
    };

    let barra_estado = container(
        row![
            text(texto_herramienta)
                .size(11)
                .color(tema::TEXTO_SECUNDARIO),
            text("|").size(11).color(tema::BORDE_SUTIL),
            text(format!("{}{}", capa_actual.nombre, aviso_capa))
                .size(11)
                .color(if capa_actual.es_editable() {
                    tema::TEXTO_SECUNDARIO
                } else {
                    tema::ACENTO_PELIGRO
                }),
            space().width(Fill),
            text(info_derecha).size(11).color(tema::TEXTO_TENUE),
        ]
        .spacing(8)
        .align_y(Center),
    )
    .width(Fill)
    .padding([4, 10])
    .style(tema::barra_pie);

    column![
        container(lienzo_widget).width(Fill).height(Fill),
        rule::horizontal(1).style(tema::separador),
        barra_estado,
    ]
    .width(Fill)
    .height(Fill)
    .into()
}

#[derive(Default)]
struct EstadoInteraccion {
    arrastrando: bool,
    inicio_seleccion: Option<Point>,
}

struct ProgramaLienzo<'a> {
    documento: &'a DocumentoVectorial,
    config: &'a ConfigPincel,
}

impl canvas::Program<Message> for ProgramaLienzo<'_> {
    type State = EstadoInteraccion;

    fn update(
        &self,
        state: &mut Self::State,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        match event {
            canvas::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.arrastrando {
                    state.arrastrando = false;
                    state.inicio_seleccion = None;
                    return match self.config.herramienta {
                        Herramienta::Recortar | Herramienta::Seleccionar => {
                            Some(canvas::Action::request_redraw().and_capture())
                        }
                        _ => Some(canvas::Action::publish(Message::FinalizarTrazo).and_capture()),
                    };
                }
                return Some(canvas::Action::request_redraw());
            }
            canvas::Event::Mouse(mouse::Event::CursorLeft) => {
                return Some(canvas::Action::request_redraw());
            }
            _ => {}
        }

        // Marquee Selection tool (M)
        if self.config.herramienta == Herramienta::Seleccionar {
            return match event {
                canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                    let pos = cursor.position_in(bounds)?;
                    state.arrastrando = true;
                    state.inicio_seleccion = Some(pos);
                    Some(
                        canvas::Action::publish(Message::ActualizarSeleccion(Rectangle::new(
                            pos,
                            Size::ZERO,
                        )))
                        .and_capture(),
                    )
                }
                canvas::Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                    if !state.arrastrando {
                        return None;
                    }
                    let inicio = state.inicio_seleccion?;
                    let pos = cursor.position_from(bounds.position())?;
                    let x0 = inicio.x.min(pos.x).clamp(0.0, bounds.width);
                    let y0 = inicio.y.min(pos.y).clamp(0.0, bounds.height);
                    let x1 = inicio.x.max(pos.x).clamp(0.0, bounds.width);
                    let y1 = inicio.y.max(pos.y).clamp(0.0, bounds.height);
                    Some(
                        canvas::Action::publish(Message::ActualizarSeleccion(Rectangle::new(
                            Point::new(x0, y0),
                            Size::new(x1 - x0, y1 - y0),
                        )))
                        .and_capture(),
                    )
                }
                _ => None,
            };
        }

        // Crop tool (C) operating on the active layer's image
        if self.config.herramienta == Herramienta::Recortar {
            let img = self.documento.imagen_activa()?;
            let rect_f = img.rectangulo();

            return match event {
                canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                    let pos = cursor.position_in(bounds)?;
                    if !rect_f.contains(pos) {
                        return None;
                    }
                    state.arrastrando = true;
                    let nx = ((pos.x - rect_f.x) / rect_f.width).clamp(0.0, 1.0);
                    let ny = ((pos.y - rect_f.y) / rect_f.height).clamp(0.0, 1.0);
                    Some(canvas::Action::publish(Message::IniciarRecorte(nx, ny)).and_capture())
                }
                canvas::Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                    if !state.arrastrando {
                        return None;
                    }
                    let pos = cursor.position_from(bounds.position())?;
                    let nx = ((pos.x - rect_f.x) / rect_f.width).clamp(0.0, 1.0);
                    let ny = ((pos.y - rect_f.y) / rect_f.height).clamp(0.0, 1.0);
                    Some(
                        canvas::Action::publish(Message::ActualizarRecorte(nx, ny)).and_capture(),
                    )
                }
                _ => None,
            };
        }

        let posicion = cursor.position_in(bounds)?;

        // Eyedropper tool (I)
        if self.config.herramienta == Herramienta::Cuentagotas {
            if let canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event {
                return Some(
                    canvas::Action::publish(Message::MuestrearColor(posicion)).and_capture(),
                );
            }
            return None;
        }

        // Brush (B), Eraser (E), Move (V), Fill (G)
        match event {
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                state.arrastrando = true;
                Some(
                    canvas::Action::publish(Message::IniciarTrazo(posicion, bounds.size()))
                        .and_capture(),
                )
            }
            canvas::Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if state.arrastrando {
                    Some(canvas::Action::publish(Message::ContinuarTrazo(posicion)).and_capture())
                } else {
                    Some(canvas::Action::request_redraw())
                }
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        // Layer 1: canvas surface & optional dot grid
        let mut fondo = canvas::Frame::new(renderer, bounds.size());
        fondo.fill_rectangle(
            Point::ORIGIN,
            bounds.size(),
            self.config.fondo_lienzo.color_fondo(),
        );

        if self.config.mostrar_cuadricula {
            let color_punto = self.config.fondo_lienzo.color_cuadricula();
            let mut y = PASO_CUADRICULA * 0.5;
            while y < bounds.height {
                let mut x = PASO_CUADRICULA * 0.5;
                while x < bounds.width {
                    fondo.fill(&Path::circle(Point::new(x, y), 1.0), color_punto);
                    x += PASO_CUADRICULA;
                }
                y += PASO_CUADRICULA;
            }
        }

        // Layer 2: all visible layers (images + strokes in strict z-order)
        let capas = self.documento.dibujar_capas(renderer, bounds.size());

        // Layer 3: active bounding box, marquee selection, crop mask and tool cursor
        let mut superposicion = canvas::Frame::new(renderer, bounds.size());

        // Show subtle bounding frame around active image layer while Move tool is active
        if self.config.herramienta == Herramienta::Mover
            && let Some(img) = self.documento.imagen_activa()
        {
            let r = img.rectangulo();
            superposicion.stroke(
                &Path::rectangle(r.position(), r.size()),
                Stroke::default()
                    .with_color(tema::ACENTO_SELECCION)
                    .with_width(1.2),
            );
        }

        // Marquee selection rectangle (classic dual-contrast dashed outline)
        if let Some(sel) = self.documento.seleccion
            && sel.width > 1.0
            && sel.height > 1.0
        {
            let rect_path = Path::rectangle(sel.position(), sel.size());
            superposicion.stroke(
                &rect_path,
                Stroke::default()
                    .with_color(Color::from_rgba(0.0, 0.0, 0.0, 0.75))
                    .with_width(1.2),
            );
            superposicion.stroke(
                &rect_path,
                Stroke {
                    width: 1.2,
                    style: canvas::Style::Solid(Color::WHITE),
                    line_dash: LineDash {
                        segments: &[5.0, 4.0],
                        offset: 0,
                    },
                    ..Stroke::default()
                },
            );
        }

        // Crop overlay on active image layer
        if let (Some(recorte), Some(img)) =
            (self.documento.recorte_activo, self.documento.imagen_activa())
        {
            let rect_f = img.rectangulo();
            let (rx, ry, rw, rh) = recorte.rect_ordenado();
            let cx = rect_f.x + rx * rect_f.width;
            let cy = rect_f.y + ry * rect_f.height;
            let cw = rw * rect_f.width;
            let ch = rh * rect_f.height;

            let sombra = Color::from_rgba(0.0, 0.0, 0.0, 0.55);
            superposicion.fill_rectangle(
                rect_f.position(),
                Size::new(rect_f.width, (cy - rect_f.y).max(0.0)),
                sombra,
            );
            superposicion.fill_rectangle(
                Point::new(rect_f.x, cy + ch),
                Size::new(
                    rect_f.width,
                    (rect_f.y + rect_f.height - (cy + ch)).max(0.0),
                ),
                sombra,
            );
            superposicion.fill_rectangle(
                Point::new(rect_f.x, cy),
                Size::new((cx - rect_f.x).max(0.0), ch),
                sombra,
            );
            superposicion.fill_rectangle(
                Point::new(cx + cw, cy),
                Size::new((rect_f.x + rect_f.width - (cx + cw)).max(0.0), ch),
                sombra,
            );

            if cw > 8.0 && ch > 8.0 {
                let guia = Stroke::default()
                    .with_color(Color::from_rgba(1.0, 1.0, 1.0, 0.35))
                    .with_width(1.0);
                let tercios = Path::new(|b| {
                    b.move_to(Point::new(cx + cw / 3.0, cy));
                    b.line_to(Point::new(cx + cw / 3.0, cy + ch));
                    b.move_to(Point::new(cx + cw * 2.0 / 3.0, cy));
                    b.line_to(Point::new(cx + cw * 2.0 / 3.0, cy + ch));
                    b.move_to(Point::new(cx, cy + ch / 3.0));
                    b.line_to(Point::new(cx + cw, cy + ch / 3.0));
                    b.move_to(Point::new(cx, cy + ch * 2.0 / 3.0));
                    b.line_to(Point::new(cx + cw, cy + ch * 2.0 / 3.0));
                });
                superposicion.stroke(&tercios, guia);
            }

            superposicion.stroke(
                &Path::rectangle(Point::new(cx, cy), Size::new(cw, ch)),
                Stroke::default().with_color(Color::WHITE).with_width(1.5),
            );
        }

        // Brush / Eraser cursor ring
        if let Some(centro) = cursor.position_in(bounds) {
            let radio = self.config.radio_puntero();
            let contraste = self.config.fondo_lienzo.color_contraste_puntero();
            let interno = self.config.fondo_lienzo.color_interno_puntero();

            match self.config.herramienta {
                Herramienta::Dibujar => {
                    superposicion.stroke(
                        &Path::circle(centro, radio),
                        Stroke::default().with_color(contraste).with_width(1.2),
                    );
                    if radio > 3.5 {
                        superposicion.stroke(
                            &Path::circle(centro, radio - 1.2),
                            Stroke::default().with_color(interno).with_width(1.0),
                        );
                    }
                }
                Herramienta::Borrar => {
                    superposicion.stroke(
                        &Path::circle(centro, radio),
                        Stroke {
                            width: 1.3,
                            style: canvas::Style::Solid(contraste),
                            line_dash: LineDash {
                                segments: &[4.0, 3.0],
                                offset: 0,
                            },
                            ..Stroke::default()
                        },
                    );
                    superposicion.fill(&Path::circle(centro, 1.2), contraste);
                }
                _ => {}
            }
        }

        vec![
            fondo.into_geometry(),
            capas,
            superposicion.into_geometry(),
        ]
    }

    fn mouse_interaction(
        &self,
        _state: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if !cursor.is_over(bounds) {
            return mouse::Interaction::default();
        }
        match self.config.herramienta {
            Herramienta::Mover => mouse::Interaction::Grab,
            _ => mouse::Interaction::Crosshair,
        }
    }
}
