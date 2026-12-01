#![allow(dead_code)]
use std::fs::read_dir;
use iced::widget::canvas;
use iced::{mouse, Element, Fill, Point, Rectangle, Renderer, Theme};
use iced::widget::canvas::{ Cache };


// Configuración del lienzo (radio del indicador del puntero)
#[derive(Debug)]
struct Circle {
    radius: f32,
}

// Estado interno del lienzo: indica si se está dibujando y guarda los trazos
#[derive(Default)]
struct CanvasState {
    draw: bool,
    points: Vec<Vec<Point>>,
    cache: Cache
}

impl<Message> canvas::Program<Message> for Circle {
    type State = CanvasState;

    // Procesa los eventos del mouse dentro del área del lienzo
    fn update(
        &self,
        state: &mut Self::State,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        // Ignora eventos si el cursor está fuera de los límites del lienzo
        let posicion = cursor.position_in(bounds)?;

        match event {
            // Al presionar clic izquierdo, inicia un trazo nuevo
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                state.draw = true;
                state.points.push(vec![posicion]);
                state.cache.clear();
                Some(canvas::Action::request_redraw())
            }
            // Al soltar clic izquierdo, deja de dibujar
            canvas::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                state.draw = false;
                Some(canvas::Action::request_redraw())
            }
            // Al mover el mouse, agrega puntos al trazo activo y pide redibujar el puntero
            canvas::Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if state.draw {
                    if let Some(trazo) = state.points.last_mut() {
                        trazo.push(posicion);
                    }
                    state.cache.clear();
                }
                Some(canvas::Action::request_redraw())
            }
            _ => None,
        }
    }

    // Dibuja el puntero y todos los trazos guardados en cada fotograma
    fn draw(
        &self,
        state: &CanvasState,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());

        // Dibuja el círculo indicador en la posición actual del cursor
        if let Some(center) = cursor.position_in(bounds) {
            let circle = canvas::Path::circle(center, self.radius);
            frame.stroke(&circle, canvas::Stroke::default());
        }

        // Recorre cada trazo y conecta sus puntos con líneas continuas
        let trazos = state.cache.draw(renderer, bounds.size(), |frame| {
            for trazo in &state.points {
                if let Some((first, rest)) = trazo.split_first() {
                    let path = canvas::Path::new(|builder| {
                        builder.move_to(*first);
                        for point in rest {
                            builder.line_to(*point);
                        }
                    });
                    frame.stroke(&path, canvas::Stroke::default());
                }
            }
        });
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        vec![trazos, frame.into_geometry()]

    }
}