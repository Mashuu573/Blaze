use iced::widget::canvas::{self, LineCap, LineJoin, Path, Stroke};
use iced::widget::Canvas;
use iced::{mouse, Color, Element, Length, Point, Rectangle, Renderer, Theme};

// Catálogo de iconos vectoriales sobrios para herramientas, capas y ventanas
#[derive(Debug, Clone, Copy)]
pub enum TipoIcono {
    Mover,
    Seleccionar,
    Pincel,
    Borrador,
    Rellenar,
    Cuentagotas,
    Recortar,
    AbrirArchivo,
    GuardarArchivo,
    Foto,
    Deshacer,
    Limpiar,
    Propiedades,
    Capas,
    Estudio,
    DividirVertical,
    DividirHorizontal,
    Maximizar,
    Restaurar,
    Cerrar,
    Restablecer,
    Ojo,
    OjoOculto,
    Candado,
    Mas,
    Duplicar,
    Fusionar,
    Arriba,
    Abajo,
}

// Crea un widget de icono vectorial cuadrado y nítido en cualquier densidad de pantalla
pub fn icono<'a, Message: 'a>(tipo: TipoIcono, tamano: f32, color: Color) -> Element<'a, Message> {
    Canvas::new(ProgramaIcono { tipo, color })
        .width(Length::Fixed(tamano))
        .height(Length::Fixed(tamano))
        .into()
}

struct ProgramaIcono {
    tipo: TipoIcono,
    color: Color,
}

impl<Message> canvas::Program<Message> for ProgramaIcono {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let w = bounds.width;
        let h = bounds.height;
        let p = |x: f32, y: f32| Point::new(x * w, y * h);

        let trazo = Stroke::default()
            .with_color(self.color)
            .with_width((w * 0.085).clamp(1.2, 1.85))
            .with_line_cap(LineCap::Round)
            .with_line_join(LineJoin::Round);

        match self.tipo {
            TipoIcono::Mover => {
                // Classic 4-way move arrows
                let ruta = Path::new(|b| {
                    b.move_to(p(0.50, 0.14));
                    b.line_to(p(0.50, 0.86));
                    b.move_to(p(0.14, 0.50));
                    b.line_to(p(0.86, 0.50));

                    b.move_to(p(0.38, 0.26));
                    b.line_to(p(0.50, 0.14));
                    b.line_to(p(0.62, 0.26));

                    b.move_to(p(0.38, 0.74));
                    b.line_to(p(0.50, 0.86));
                    b.line_to(p(0.62, 0.74));

                    b.move_to(p(0.26, 0.38));
                    b.line_to(p(0.14, 0.50));
                    b.line_to(p(0.26, 0.62));

                    b.move_to(p(0.74, 0.38));
                    b.line_to(p(0.86, 0.50));
                    b.line_to(p(0.74, 0.62));
                });
                frame.stroke(&ruta, trazo);
            }
            TipoIcono::Seleccionar => {
                // Dashed rectangular marquee selection
                let ruta = Path::new(|b| {
                    b.move_to(p(0.16, 0.32));
                    b.line_to(p(0.16, 0.16));
                    b.line_to(p(0.32, 0.16));

                    b.move_to(p(0.46, 0.16));
                    b.line_to(p(0.56, 0.16));

                    b.move_to(p(0.68, 0.16));
                    b.line_to(p(0.84, 0.16));
                    b.line_to(p(0.84, 0.32));

                    b.move_to(p(0.84, 0.46));
                    b.line_to(p(0.84, 0.56));

                    b.move_to(p(0.84, 0.68));
                    b.line_to(p(0.84, 0.84));
                    b.line_to(p(0.68, 0.84));

                    b.move_to(p(0.46, 0.84));
                    b.line_to(p(0.56, 0.84));

                    b.move_to(p(0.32, 0.84));
                    b.line_to(p(0.16, 0.84));
                    b.line_to(p(0.16, 0.68));

                    b.move_to(p(0.16, 0.46));
                    b.line_to(p(0.16, 0.56));
                });
                frame.stroke(&ruta, trazo);
            }
            TipoIcono::Pincel => {
                let cuerpo = Path::new(|b| {
                    b.move_to(p(0.74, 0.14));
                    b.line_to(p(0.86, 0.26));
                    b.line_to(p(0.42, 0.70));
                    b.line_to(p(0.30, 0.58));
                    b.close();
                });
                frame.stroke(&cuerpo, trazo);

                let punta = Path::new(|b| {
                    b.move_to(p(0.30, 0.58));
                    b.line_to(p(0.42, 0.70));
                    b.line_to(p(0.16, 0.84));
                    b.close();
                });
                frame.fill(&punta, self.color);
            }
            TipoIcono::Borrador => {
                let bloque = Path::new(|b| {
                    b.move_to(p(0.48, 0.20));
                    b.line_to(p(0.84, 0.50));
                    b.line_to(p(0.56, 0.80));
                    b.line_to(p(0.28, 0.80));
                    b.line_to(p(0.16, 0.66));
                    b.close();
                });
                frame.stroke(&bloque, trazo);

                let detalle = Path::new(|b| {
                    b.move_to(p(0.35, 0.42));
                    b.line_to(p(0.67, 0.68));
                    b.move_to(p(0.20, 0.84));
                    b.line_to(p(0.84, 0.84));
                });
                frame.stroke(&detalle, trazo);
            }
            TipoIcono::Rellenar => {
                // Tilted paint bucket with drop
                let cubo = Path::new(|b| {
                    b.move_to(p(0.44, 0.22));
                    b.line_to(p(0.76, 0.54));
                    b.line_to(p(0.48, 0.82));
                    b.line_to(p(0.16, 0.50));
                    b.close();
                    b.move_to(p(0.32, 0.34));
                    b.line_to(p(0.44, 0.14));
                });
                frame.stroke(&cubo, trazo);
                frame.fill(&Path::circle(p(0.82, 0.72), w * 0.085), self.color);
            }
            TipoIcono::Cuentagotas => {
                // Classic diagonal eyedropper
                let ruta = Path::new(|b| {
                    b.move_to(p(0.62, 0.18));
                    b.line_to(p(0.82, 0.38));
                    b.move_to(p(0.72, 0.28));
                    b.line_to(p(0.84, 0.16));
                    b.move_to(p(0.64, 0.26));
                    b.line_to(p(0.28, 0.62));
                    b.line_to(p(0.20, 0.80));
                    b.line_to(p(0.38, 0.72));
                    b.line_to(p(0.74, 0.36));
                });
                frame.stroke(&ruta, trazo);
            }
            TipoIcono::Recortar => {
                // Escuadras cruzadas clásicas de recorte
                let ruta = Path::new(|b| {
                    b.move_to(p(0.30, 0.14));
                    b.line_to(p(0.30, 0.70));
                    b.line_to(p(0.86, 0.70));
                    b.move_to(p(0.14, 0.30));
                    b.line_to(p(0.70, 0.30));
                    b.line_to(p(0.70, 0.86));
                });
                frame.stroke(&ruta, trazo);
            }
            TipoIcono::AbrirArchivo => {
                // Carpeta minimalista para abrir fotos
                let ruta = Path::new(|b| {
                    b.move_to(p(0.14, 0.26));
                    b.line_to(p(0.42, 0.26));
                    b.line_to(p(0.50, 0.36));
                    b.line_to(p(0.86, 0.36));
                    b.line_to(p(0.86, 0.78));
                    b.line_to(p(0.14, 0.78));
                    b.close();
                });
                frame.stroke(&ruta, trazo);
            }
            TipoIcono::GuardarArchivo => {
                // Flecha de descarga/exportación sobre bandeja
                let ruta = Path::new(|b| {
                    b.move_to(p(0.50, 0.18));
                    b.line_to(p(0.50, 0.62));
                    b.move_to(p(0.32, 0.46));
                    b.line_to(p(0.50, 0.64));
                    b.line_to(p(0.68, 0.46));
                    b.move_to(p(0.18, 0.66));
                    b.line_to(p(0.18, 0.82));
                    b.line_to(p(0.82, 0.82));
                    b.line_to(p(0.82, 0.66));
                });
                frame.stroke(&ruta, trazo);
            }
            TipoIcono::Foto => {
                // Marco de imagen con silueta de paisaje
                let ruta = Path::new(|b| {
                    b.move_to(p(0.14, 0.20));
                    b.line_to(p(0.86, 0.20));
                    b.line_to(p(0.86, 0.80));
                    b.line_to(p(0.14, 0.80));
                    b.close();
                    b.move_to(p(0.16, 0.68));
                    b.line_to(p(0.38, 0.46));
                    b.line_to(p(0.56, 0.62));
                    b.line_to(p(0.70, 0.50));
                    b.line_to(p(0.84, 0.68));
                });
                frame.stroke(&ruta, trazo);
                frame.fill(&Path::circle(p(0.32, 0.34), w * 0.06), self.color);
            }
            TipoIcono::Deshacer => {
                let ruta = Path::new(|b| {
                    b.move_to(p(0.34, 0.24));
                    b.line_to(p(0.16, 0.40));
                    b.line_to(p(0.34, 0.56));
                    b.move_to(p(0.18, 0.40));
                    b.line_to(p(0.64, 0.40));
                    b.quadratic_curve_to(p(0.86, 0.40), p(0.86, 0.60));
                    b.quadratic_curve_to(p(0.86, 0.80), p(0.62, 0.80));
                    b.line_to(p(0.42, 0.80));
                });
                frame.stroke(&ruta, trazo);
            }
            TipoIcono::Limpiar => {
                let ruta = Path::new(|b| {
                    b.move_to(p(0.18, 0.28));
                    b.line_to(p(0.82, 0.28));
                    b.move_to(p(0.38, 0.28));
                    b.line_to(p(0.42, 0.16));
                    b.line_to(p(0.58, 0.16));
                    b.line_to(p(0.62, 0.28));
                    b.move_to(p(0.26, 0.28));
                    b.line_to(p(0.32, 0.84));
                    b.line_to(p(0.68, 0.84));
                    b.line_to(p(0.74, 0.28));
                    b.move_to(p(0.43, 0.44));
                    b.line_to(p(0.45, 0.70));
                    b.move_to(p(0.57, 0.44));
                    b.line_to(p(0.55, 0.70));
                });
                frame.stroke(&ruta, trazo);
            }
            TipoIcono::Propiedades => {
                let rieles = Path::new(|b| {
                    b.move_to(p(0.16, 0.34));
                    b.line_to(p(0.84, 0.34));
                    b.move_to(p(0.16, 0.68));
                    b.line_to(p(0.84, 0.68));
                });
                frame.stroke(&rieles, trazo);
                frame.fill(&Path::circle(p(0.38, 0.34), w * 0.10), self.color);
                frame.fill(&Path::circle(p(0.64, 0.68), w * 0.10), self.color);
            }
            TipoIcono::Capas => {
                let capas = Path::new(|b| {
                    b.move_to(p(0.50, 0.16));
                    b.line_to(p(0.86, 0.36));
                    b.line_to(p(0.50, 0.56));
                    b.line_to(p(0.14, 0.36));
                    b.close();

                    b.move_to(p(0.14, 0.56));
                    b.line_to(p(0.50, 0.76));
                    b.line_to(p(0.86, 0.56));

                    b.move_to(p(0.14, 0.72));
                    b.line_to(p(0.50, 0.90));
                    b.line_to(p(0.86, 0.72));
                });
                frame.stroke(&capas, trazo);
            }
            TipoIcono::Estudio => {
                // Panel de información / métricas técnicas (opcional)
                let ruta = Path::new(|b| {
                    b.move_to(p(0.18, 0.22));
                    b.line_to(p(0.82, 0.22));
                    b.line_to(p(0.82, 0.78));
                    b.line_to(p(0.18, 0.78));
                    b.close();
                    b.move_to(p(0.32, 0.42));
                    b.line_to(p(0.68, 0.42));
                    b.move_to(p(0.32, 0.58));
                    b.line_to(p(0.56, 0.58));
                });
                frame.stroke(&ruta, trazo);
            }
            TipoIcono::DividirVertical => {
                let ruta = Path::new(|b| {
                    b.move_to(p(0.16, 0.20));
                    b.line_to(p(0.84, 0.20));
                    b.line_to(p(0.84, 0.80));
                    b.line_to(p(0.16, 0.80));
                    b.close();
                    b.move_to(p(0.50, 0.20));
                    b.line_to(p(0.50, 0.80));
                });
                frame.stroke(&ruta, trazo);
            }
            TipoIcono::DividirHorizontal => {
                let ruta = Path::new(|b| {
                    b.move_to(p(0.16, 0.20));
                    b.line_to(p(0.84, 0.20));
                    b.line_to(p(0.84, 0.80));
                    b.line_to(p(0.16, 0.80));
                    b.close();
                    b.move_to(p(0.16, 0.50));
                    b.line_to(p(0.84, 0.50));
                });
                frame.stroke(&ruta, trazo);
            }
            TipoIcono::Maximizar => {
                let ruta = Path::new(|b| {
                    b.move_to(p(0.20, 0.42));
                    b.line_to(p(0.20, 0.20));
                    b.line_to(p(0.42, 0.20));

                    b.move_to(p(0.58, 0.20));
                    b.line_to(p(0.80, 0.20));
                    b.line_to(p(0.80, 0.42));

                    b.move_to(p(0.80, 0.58));
                    b.line_to(p(0.80, 0.80));
                    b.line_to(p(0.58, 0.80));

                    b.move_to(p(0.42, 0.80));
                    b.line_to(p(0.20, 0.80));
                    b.line_to(p(0.20, 0.58));
                });
                frame.stroke(&ruta, trazo);
            }
            TipoIcono::Restaurar => {
                let ruta = Path::new(|b| {
                    b.move_to(p(0.20, 0.36));
                    b.line_to(p(0.64, 0.36));
                    b.line_to(p(0.64, 0.80));
                    b.line_to(p(0.20, 0.80));
                    b.close();

                    b.move_to(p(0.36, 0.36));
                    b.line_to(p(0.36, 0.20));
                    b.line_to(p(0.80, 0.20));
                    b.line_to(p(0.80, 0.64));
                    b.line_to(p(0.64, 0.64));
                });
                frame.stroke(&ruta, trazo);
            }
            TipoIcono::Cerrar => {
                let ruta = Path::new(|b| {
                    b.move_to(p(0.24, 0.24));
                    b.line_to(p(0.76, 0.76));
                    b.move_to(p(0.76, 0.24));
                    b.line_to(p(0.24, 0.76));
                });
                frame.stroke(&ruta, trazo);
            }
            TipoIcono::Restablecer => {
                let ruta = Path::new(|b| {
                    b.move_to(p(0.16, 0.18));
                    b.line_to(p(0.84, 0.18));
                    b.line_to(p(0.84, 0.82));
                    b.line_to(p(0.16, 0.82));
                    b.close();
                    b.move_to(p(0.60, 0.18));
                    b.line_to(p(0.60, 0.82));
                    b.move_to(p(0.60, 0.52));
                    b.line_to(p(0.84, 0.52));
                });
                frame.stroke(&ruta, trazo);
            }
            TipoIcono::Ojo => {
                let contorno = Path::new(|b| {
                    b.move_to(p(0.12, 0.50));
                    b.quadratic_curve_to(p(0.50, 0.18), p(0.88, 0.50));
                    b.quadratic_curve_to(p(0.50, 0.82), p(0.12, 0.50));
                });
                frame.stroke(&contorno, trazo);
                frame.fill(&Path::circle(p(0.50, 0.50), w * 0.12), self.color);
            }
            TipoIcono::OjoOculto => {
                let contorno = Path::new(|b| {
                    b.move_to(p(0.12, 0.50));
                    b.quadratic_curve_to(p(0.50, 0.22), p(0.88, 0.50));
                    b.move_to(p(0.20, 0.80));
                    b.line_to(p(0.80, 0.20));
                });
                frame.stroke(&contorno, trazo);
            }
            TipoIcono::Candado => {
                let cuerpo = Path::new(|b| {
                    b.move_to(p(0.24, 0.48));
                    b.line_to(p(0.76, 0.48));
                    b.line_to(p(0.76, 0.84));
                    b.line_to(p(0.24, 0.84));
                    b.close();

                    b.move_to(p(0.34, 0.48));
                    b.line_to(p(0.34, 0.34));
                    b.quadratic_curve_to(p(0.34, 0.18), p(0.50, 0.18));
                    b.quadratic_curve_to(p(0.66, 0.18), p(0.66, 0.34));
                    b.line_to(p(0.66, 0.48));
                });
                frame.stroke(&cuerpo, trazo);
            }
            TipoIcono::Mas => {
                let ruta = Path::new(|b| {
                    b.move_to(p(0.50, 0.20));
                    b.line_to(p(0.50, 0.80));
                    b.move_to(p(0.20, 0.50));
                    b.line_to(p(0.80, 0.50));
                });
                frame.stroke(&ruta, trazo);
            }
            TipoIcono::Duplicar => {
                let ruta = Path::new(|b| {
                    b.move_to(p(0.18, 0.34));
                    b.line_to(p(0.66, 0.34));
                    b.line_to(p(0.66, 0.82));
                    b.line_to(p(0.18, 0.82));
                    b.close();

                    b.move_to(p(0.34, 0.34));
                    b.line_to(p(0.34, 0.18));
                    b.line_to(p(0.82, 0.18));
                    b.line_to(p(0.82, 0.66));
                    b.line_to(p(0.66, 0.66));
                });
                frame.stroke(&ruta, trazo);
            }
            TipoIcono::Fusionar => {
                // Downward arrow merging onto bottom layer plane
                let ruta = Path::new(|b| {
                    b.move_to(p(0.50, 0.16));
                    b.line_to(p(0.50, 0.60));
                    b.move_to(p(0.32, 0.44));
                    b.line_to(p(0.50, 0.62));
                    b.line_to(p(0.68, 0.44));
                    b.move_to(p(0.18, 0.78));
                    b.line_to(p(0.82, 0.78));
                });
                frame.stroke(&ruta, trazo);
            }
            TipoIcono::Arriba => {
                let ruta = Path::new(|b| {
                    b.move_to(p(0.24, 0.62));
                    b.line_to(p(0.50, 0.34));
                    b.line_to(p(0.76, 0.62));
                });
                frame.stroke(&ruta, trazo);
            }
            TipoIcono::Abajo => {
                let ruta = Path::new(|b| {
                    b.move_to(p(0.24, 0.38));
                    b.line_to(p(0.50, 0.66));
                    b.line_to(p(0.76, 0.38));
                });
                frame.stroke(&ruta, trazo);
            }
        }

        vec![frame.into_geometry()]
    }
}
