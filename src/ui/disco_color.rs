use std::f32::consts::{FRAC_1_SQRT_2, TAU};

use iced::widget::canvas::{self, Path, Stroke};
use iced::widget::Canvas;
use iced::{mouse, Color, Element, Length, Point, Rectangle, Renderer, Size, Theme};

use crate::app::Message;
use crate::engine::color::ColorHsv;
use crate::ui::tema;

// Cantidad de segmentos del anillo de matiz y resolución de la grilla S/V interna
const SEGMENTOS_ANILLO: usize = 90;
const CELDAS_SV: usize = 24;
const GROSOR_ANILLO: f32 = 15.0;

// Construye el widget interactivo de disco cromático HSV (anillo de matiz + cuadro S/V)
pub fn vista<'a>(hsv: ColorHsv, tamano: f32) -> Element<'a, Message> {
    Canvas::new(ProgramaDiscoColor { hsv })
        .width(Length::Fixed(tamano))
        .height(Length::Fixed(tamano))
        .into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum ZonaArrastre {
    #[default]
    Ninguna,
    Anillo,
    Cuadro,
}

#[derive(Default)]
struct EstadoDisco {
    arrastre: ZonaArrastre,
}

struct ProgramaDiscoColor {
    hsv: ColorHsv,
}

// Geometría derivada del rectángulo del disco para compartir entre update y draw
struct GeometriaDisco {
    centro: Point,
    radio_ext: f32,
    radio_int: f32,
    cuadro: Rectangle,
}

impl GeometriaDisco {
    fn desde_bounds(bounds: Rectangle) -> Self {
        let lado = bounds.width.min(bounds.height);
        let centro = Point::new(bounds.width * 0.5, bounds.height * 0.5);
        let radio_ext = (lado * 0.5 - 3.0).max(20.0);
        let radio_int = (radio_ext - GROSOR_ANILLO).max(10.0);
        let semi_lado = ((radio_int - 6.0) * FRAC_1_SQRT_2).max(8.0);
        let cuadro = Rectangle::new(
            Point::new(centro.x - semi_lado, centro.y - semi_lado),
            Size::new(semi_lado * 2.0, semi_lado * 2.0),
        );

        Self {
            centro,
            radio_ext,
            radio_int,
            cuadro,
        }
    }

    // Calcula el matiz [0..360) desde la posición del cursor respecto al centro
    fn matiz_en(&self, pos: Point) -> f32 {
        let angulo = (pos.y - self.centro.y).atan2(pos.x - self.centro.x);
        angulo.to_degrees().rem_euclid(360.0)
    }

    // Calcula saturación y brillo [0..=1] dentro del cuadrado S/V
    fn sv_en(&self, pos: Point) -> (f32, f32) {
        let s = ((pos.x - self.cuadro.x) / self.cuadro.width).clamp(0.0, 1.0);
        let v = (1.0 - (pos.y - self.cuadro.y) / self.cuadro.height).clamp(0.0, 1.0);
        (s, v)
    }
}

impl canvas::Program<Message> for ProgramaDiscoColor {
    type State = EstadoDisco;

    fn update(
        &self,
        state: &mut Self::State,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        let geo = GeometriaDisco::desde_bounds(bounds);

        match event {
            canvas::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.arrastre != ZonaArrastre::Ninguna {
                    state.arrastre = ZonaArrastre::Ninguna;
                    return Some(
                        canvas::Action::publish(Message::ConfirmarColorActual).and_capture(),
                    );
                }
                None
            }
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let pos = cursor.position_in(bounds)?;

                if geo.cuadro.contains(pos) {
                    state.arrastre = ZonaArrastre::Cuadro;
                    let (s, v) = geo.sv_en(pos);
                    return Some(
                        canvas::Action::publish(Message::CambiarColorHsv {
                            h: self.hsv.h,
                            s,
                            v,
                        })
                        .and_capture(),
                    );
                }

                let dx = pos.x - geo.centro.x;
                let dy = pos.y - geo.centro.y;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist >= geo.radio_int - 4.0 && dist <= geo.radio_ext + 4.0 {
                    state.arrastre = ZonaArrastre::Anillo;
                    let h = geo.matiz_en(pos);
                    return Some(
                        canvas::Action::publish(Message::CambiarColorHsv {
                            h,
                            s: self.hsv.s,
                            v: self.hsv.v,
                        })
                        .and_capture(),
                    );
                }

                None
            }
            canvas::Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if state.arrastre == ZonaArrastre::Ninguna {
                    return None;
                }

                // Permite arrastrar suavemente incluso si el cursor sale del área del disco
                let pos = cursor.position_from(bounds.position())?;
                match state.arrastre {
                    ZonaArrastre::Anillo => {
                        let h = geo.matiz_en(pos);
                        Some(
                            canvas::Action::publish(Message::CambiarColorHsv {
                                h,
                                s: self.hsv.s,
                                v: self.hsv.v,
                            })
                            .and_capture(),
                        )
                    }
                    ZonaArrastre::Cuadro => {
                        let (s, v) = geo.sv_en(pos);
                        Some(
                            canvas::Action::publish(Message::CambiarColorHsv {
                                h: self.hsv.h,
                                s,
                                v,
                            })
                            .and_capture(),
                        )
                    }
                    ZonaArrastre::Ninguna => None,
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
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let geo = GeometriaDisco::desde_bounds(bounds);

        // 1. Anillo exterior de matiz (360 grados)
        let paso = TAU / SEGMENTOS_ANILLO as f32;
        let solape = 0.008;
        for i in 0..SEGMENTOS_ANILLO {
            let a0 = i as f32 * paso;
            let a1 = (i + 1) as f32 * paso + solape;
            let grados = (i as f32 + 0.5) * (360.0 / SEGMENTOS_ANILLO as f32);
            let color = ColorHsv {
                h: grados,
                s: 1.0,
                v: 1.0,
            }
            .a_rgb()
            .a_color(1.0);

            let segmento = Path::new(|b| {
                b.move_to(Point::new(
                    geo.centro.x + a0.cos() * geo.radio_int,
                    geo.centro.y + a0.sin() * geo.radio_int,
                ));
                b.line_to(Point::new(
                    geo.centro.x + a0.cos() * geo.radio_ext,
                    geo.centro.y + a0.sin() * geo.radio_ext,
                ));
                b.line_to(Point::new(
                    geo.centro.x + a1.cos() * geo.radio_ext,
                    geo.centro.y + a1.sin() * geo.radio_ext,
                ));
                b.line_to(Point::new(
                    geo.centro.x + a1.cos() * geo.radio_int,
                    geo.centro.y + a1.sin() * geo.radio_int,
                ));
                b.close();
            });
            frame.fill(&segmento, color);
        }

        // Contornos finos del anillo para delimitarlo del fondo
        let contorno = Stroke::default()
            .with_color(tema::FONDO_SEPARADOR)
            .with_width(1.0);
        frame.stroke(&Path::circle(geo.centro, geo.radio_ext), contorno);
        frame.stroke(&Path::circle(geo.centro, geo.radio_int), contorno);

        // 2. Cuadrado interno de saturación (X) y brillo (Y)
        let ancho_celda = geo.cuadro.width / CELDAS_SV as f32;
        let alto_celda = geo.cuadro.height / CELDAS_SV as f32;

        for fila in 0..CELDAS_SV {
            let v = 1.0 - (fila as f32 + 0.5) / CELDAS_SV as f32;
            for col in 0..CELDAS_SV {
                let s = (col as f32 + 0.5) / CELDAS_SV as f32;
                let color = ColorHsv {
                    h: self.hsv.h,
                    s,
                    v,
                }
                .a_rgb()
                .a_color(1.0);

                frame.fill_rectangle(
                    Point::new(
                        geo.cuadro.x + col as f32 * ancho_celda,
                        geo.cuadro.y + fila as f32 * alto_celda,
                    ),
                    Size::new(ancho_celda + 0.6, alto_celda + 0.6),
                    color,
                );
            }
        }

        frame.stroke(
            &Path::rectangle(geo.cuadro.position(), geo.cuadro.size()),
            contorno,
        );

        // 3. Indicador de matiz sobre el anillo
        let ang_h = self.hsv.h.to_radians();
        let radio_medio = (geo.radio_int + geo.radio_ext) * 0.5;
        let punto_h = Point::new(
            geo.centro.x + ang_h.cos() * radio_medio,
            geo.centro.y + ang_h.sin() * radio_medio,
        );
        dibujar_reticula(&mut frame, punto_h, 5.0);

        // 4. Indicador de saturación y brillo dentro del cuadrado
        let punto_sv = Point::new(
            geo.cuadro.x + self.hsv.s * geo.cuadro.width,
            geo.cuadro.y + (1.0 - self.hsv.v) * geo.cuadro.height,
        );
        dibujar_reticula(&mut frame, punto_sv, 5.0);

        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        _state: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if cursor.is_over(bounds) {
            mouse::Interaction::Crosshair
        } else {
            mouse::Interaction::default()
        }
    }
}

// Dibuja un punto selector con doble aro (negro + blanco) legible sobre cualquier color
fn dibujar_reticula(frame: &mut canvas::Frame, centro: Point, radio: f32) {
    frame.stroke(
        &Path::circle(centro, radio + 1.0),
        Stroke::default().with_color(Color::BLACK).with_width(1.5),
    );
    frame.stroke(
        &Path::circle(centro, radio),
        Stroke::default().with_color(Color::WHITE).with_width(1.5),
    );
}
