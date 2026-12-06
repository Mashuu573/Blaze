pub mod panel;

use iced::event;
use iced::keyboard::{self, key};
use iced::widget::{button, container, pane_grid, row, text, tooltip};
use iced::{Center, Element, Fill, Length, Point, Rectangle, Size, Subscription, Theme};

use crate::app::panel::{distribucion_inicial, PanelVentana, TipoPanel};
use crate::engine::color::{CanalRgb, ColorRgb, ModoColor};
use crate::engine::herramienta::{ConfigPincel, FondoLienzo, Herramienta};
use crate::engine::raster::{exportar_capas_compuestas, FiltroFoto, RecorteNormalizado};
use crate::engine::vector::DocumentoVectorial;
use crate::ui::barra_herramientas;
use crate::ui::iconos::{icono, TipoIcono};
use crate::ui::paneles;
use crate::ui::tema;

// GUI entry point for Blaze
pub fn ejecutar() -> iced::Result {
    iced::application(BlazeApp::default, BlazeApp::update, BlazeApp::view)
        .title("Blaze")
        .theme(BlazeApp::theme)
        .subscription(BlazeApp::subscription)
        .window_size(Size::new(1360.0, 820.0))
        .centered()
        .antialiasing(true)
        .run()
}

// Application messages for tools, color, layers, selection, photo editing and dockable panes
#[derive(Debug, Clone)]
pub enum Message {
    // Tool & brush settings
    SeleccionarHerramienta(Herramienta),
    CambiarTamano(f32),
    CambiarOpacidad(f32),
    CambiarFondo(FondoLienzo),
    AlternarCuadricula,

    // Color picker (HSV wheel, RGB, HEX, swatches & recent history)
    CambiarModoColor(ModoColor),
    CambiarColorHsv { h: f32, s: f32, v: f32 },
    CambiarCanalRgb(CanalRgb, u8),
    CambiarTextoCanalRgb(CanalRgb, String),
    CambiarHexTexto(String),
    SeleccionarColorPaleta(ColorRgb),
    ConfirmarColorActual,
    MuestrearColor(Point),

    // Canvas drawing, erasing, moving & filling
    IniciarTrazo(Point, Size),
    ContinuarTrazo(Point),
    FinalizarTrazo,
    Deshacer,
    LimpiarLienzo,

    // Marquee selection actions
    ActualizarSeleccion(Rectangle),
    CopiarSeleccionANuevaCapa,
    CortarSeleccionANuevaCapa,
    EliminarSeleccion,
    RellenarSeleccion,
    RecortarASeleccion,
    Deseleccionar,

    // Layer management & moving images between layers
    AgregarCapa,
    DuplicarCapaActiva,
    FusionarCapaAbajo,
    EliminarCapaActiva,
    SeleccionarCapa(usize),
    AlternarVisibilidadCapa(usize),
    AlternarBloqueoCapa(usize),
    SubirCapaActiva,
    BajarCapaActiva,
    CambiarOpacidadCapa(f32),
    RenombrarCapaActiva(String),
    MoverImagenACapa(usize),
    QuitarImagenCapaActiva,

    // Photo import/export, transforms, adjustments and crop
    AbrirFotoDialogo,
    ColocarFotoEnCapaActivaDialogo,
    ExportarImagenDialogo,
    RotarFotoIzquierda,
    RotarFotoDerecha,
    VoltearFotoHorizontal,
    VoltearFotoVertical,
    CambiarBrilloFoto(f32),
    CambiarContrasteFoto(f32),
    CambiarSaturacionFoto(f32),
    CambiarTemperaturaFoto(f32),
    CambiarDesenfoqueFoto(u8),
    CambiarFiltroFoto(FiltroFoto),
    RestablecerAjustesFoto,
    IniciarRecorte(f32, f32),
    ActualizarRecorte(f32, f32),
    AplicarRecorte,
    CancelarRecorte,

    // Dockable windows (PaneGrid)
    PanelClic(pane_grid::Pane),
    PanelArrastrado(pane_grid::DragEvent),
    PanelRedimensionado(pane_grid::ResizeEvent),
    DividirPanel(pane_grid::Axis, pane_grid::Pane),
    AlternarMaximizar(pane_grid::Pane),
    CerrarPanel(pane_grid::Pane),
    AbrirPanel(TipoPanel),
    AlternarPanel(TipoPanel),
    RestablecerVentanas,

    // Global keyboard shortcuts (ignored when a text input captures the key)
    EventoTeclado(keyboard::Event),
}

// Root state for Blaze
pub struct BlazeApp {
    panes: pane_grid::State<PanelVentana>,
    panel_enfocado: Option<pane_grid::Pane>,
    documento: DocumentoVectorial,
    config: ConfigPincel,
    ultimo_tamano_lienzo: Size,
}

impl Default for BlazeApp {
    fn default() -> Self {
        let panes = distribucion_inicial();
        let panel_enfocado = panes
            .iter()
            .find(|(_, p)| p.tipo == TipoPanel::Lienzo)
            .map(|(&pane, _)| pane);

        Self {
            panes,
            panel_enfocado,
            documento: DocumentoVectorial::default(),
            config: ConfigPincel::default(),
            ultimo_tamano_lienzo: Size::new(760.0, 680.0),
        }
    }
}

impl BlazeApp {
    fn theme(&self) -> Theme {
        tema::tema_escritorio()
    }

    fn subscription(&self) -> Subscription<Message> {
        event::listen_with(|evento, estado, _ventana| {
            if estado == event::Status::Captured {
                return None;
            }
            if let event::Event::Keyboard(teclado) = evento {
                Some(Message::EventoTeclado(teclado))
            } else {
                None
            }
        })
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::SeleccionarHerramienta(herramienta) => {
                self.config.herramienta = herramienta;
                if herramienta != Herramienta::Recortar {
                    self.documento.recorte_activo = None;
                }
            }
            Message::CambiarTamano(valor) => {
                self.config.establecer_tamano_activo(valor);
            }
            Message::CambiarOpacidad(valor) => {
                self.config.opacidad = valor.clamp(0.05, 1.0);
            }
            Message::CambiarFondo(fondo) => {
                self.config.fondo_lienzo = fondo;
                self.documento.limpiar_cache();
            }
            Message::AlternarCuadricula => {
                self.config.mostrar_cuadricula = !self.config.mostrar_cuadricula;
            }
            Message::CambiarModoColor(modo) => {
                self.config.color.modo = modo;
            }
            Message::CambiarColorHsv { h, s, v } => {
                self.config.color.establecer_hsv(h, s, v);
                if self.config.herramienta == Herramienta::Borrar {
                    self.config.herramienta = Herramienta::Dibujar;
                }
            }
            Message::CambiarCanalRgb(canal, valor) => {
                let mut rgb = self.config.color.rgb;
                match canal {
                    CanalRgb::R => rgb.r = valor,
                    CanalRgb::G => rgb.g = valor,
                    CanalRgb::B => rgb.b = valor,
                }
                self.config.color.establecer_rgb(rgb, false);
            }
            Message::CambiarTextoCanalRgb(canal, texto) => {
                self.config.color.actualizar_texto_canal(canal, texto);
            }
            Message::CambiarHexTexto(texto) => {
                self.config.color.actualizar_texto_hex(texto);
            }
            Message::SeleccionarColorPaleta(rgb) => {
                self.config.color.establecer_rgb(rgb, true);
            }
            Message::ConfirmarColorActual => {
                let actual = self.config.color.rgb;
                self.config.color.registrar_reciente(actual);
            }
            Message::MuestrearColor(posicion) => {
                let muestreado = self
                    .documento
                    .muestrear_color(posicion, self.config.fondo_lienzo.color_fondo());
                self.config.color.establecer_rgb(muestreado, true);
                self.documento.ultimo_mensaje = Some(format!("Sampled {}", muestreado.a_hex()));
            }
            Message::IniciarTrazo(posicion, tamano_lienzo) => {
                self.ultimo_tamano_lienzo = tamano_lienzo;
                let inicio = self.documento.iniciar_accion(posicion, &self.config);
                if inicio
                    && matches!(
                        self.config.herramienta,
                        Herramienta::Dibujar | Herramienta::Rellenar
                    )
                {
                    let actual = self.config.color.rgb;
                    self.config.color.registrar_reciente(actual);
                }
            }
            Message::ContinuarTrazo(posicion) => {
                self.documento.continuar_accion(posicion, &self.config);
            }
            Message::FinalizarTrazo => {
                self.documento.finalizar_accion();
            }
            Message::Deshacer => {
                let _ = self.documento.deshacer();
            }
            Message::LimpiarLienzo => {
                self.documento.limpiar_capa_activa();
            }
            Message::ActualizarSeleccion(rect) => {
                self.documento.seleccion = Some(rect);
            }
            Message::CopiarSeleccionANuevaCapa => {
                if self.documento.copiar_seleccion_a_nueva_capa(false) {
                    self.config.herramienta = Herramienta::Mover;
                }
            }
            Message::CortarSeleccionANuevaCapa => {
                if self.documento.copiar_seleccion_a_nueva_capa(true) {
                    self.config.herramienta = Herramienta::Mover;
                }
            }
            Message::EliminarSeleccion => {
                let _ = self.documento.eliminar_seleccion();
            }
            Message::RellenarSeleccion => {
                if self.documento.rellenar_seleccion(&self.config) {
                    let actual = self.config.color.rgb;
                    self.config.color.registrar_reciente(actual);
                }
            }
            Message::RecortarASeleccion => {
                let _ = self.documento.recortar_a_seleccion();
            }
            Message::Deseleccionar => {
                self.documento.seleccion = None;
            }
            Message::AgregarCapa => {
                self.documento.agregar_capa();
            }
            Message::DuplicarCapaActiva => {
                self.documento.duplicar_capa_activa();
            }
            Message::FusionarCapaAbajo => {
                let _ = self.documento.fusionar_hacia_abajo();
            }
            Message::EliminarCapaActiva => {
                self.documento.eliminar_capa_activa();
            }
            Message::SeleccionarCapa(indice) => {
                self.documento.seleccionar_capa(indice);
            }
            Message::AlternarVisibilidadCapa(indice) => {
                self.documento.alternar_visibilidad(indice);
            }
            Message::AlternarBloqueoCapa(indice) => {
                self.documento.alternar_bloqueo(indice);
            }
            Message::SubirCapaActiva => {
                self.documento.subir_capa_activa();
            }
            Message::BajarCapaActiva => {
                self.documento.bajar_capa_activa();
            }
            Message::CambiarOpacidadCapa(opacidad) => {
                self.documento.establecer_opacidad_capa_activa(opacidad);
            }
            Message::RenombrarCapaActiva(nombre) => {
                self.documento.renombrar_capa_activa(nombre);
            }
            Message::MoverImagenACapa(indice_destino) => {
                let _ = self.documento.mover_imagen_a_capa(indice_destino);
            }
            Message::QuitarImagenCapaActiva => {
                self.documento.quitar_imagen_capa_activa();
                if self.config.herramienta == Herramienta::Recortar {
                    self.config.herramienta = Herramienta::Dibujar;
                }
            }
            Message::AbrirFotoDialogo => {
                let archivo = rfd::FileDialog::new()
                    .set_title("Open Image as Layer")
                    .add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp"])
                    .pick_file();

                if let Some(ruta) = archivo {
                    match self
                        .documento
                        .cargar_foto_en_nueva_capa(&ruta, self.ultimo_tamano_lienzo)
                    {
                        Ok(()) => {
                            self.abrir_o_enfocar_panel(TipoPanel::Foto);
                        }
                        Err(err) => {
                            self.documento.ultimo_mensaje = Some(err);
                        }
                    }
                }
            }
            Message::ColocarFotoEnCapaActivaDialogo => {
                let archivo = rfd::FileDialog::new()
                    .set_title("Place Image in Active Layer")
                    .add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp"])
                    .pick_file();

                if let Some(ruta) = archivo {
                    if let Err(err) = self
                        .documento
                        .colocar_foto_en_capa_activa(&ruta, self.ultimo_tamano_lienzo)
                    {
                        self.documento.ultimo_mensaje = Some(err);
                    }
                }
            }
            Message::ExportarImagenDialogo => {
                let archivo = rfd::FileDialog::new()
                    .set_title("Export Image")
                    .set_file_name("blaze_export.png")
                    .add_filter("PNG", &["png"])
                    .add_filter("JPEG", &["jpg", "jpeg"])
                    .add_filter("WebP", &["webp"])
                    .add_filter("BMP", &["bmp"])
                    .save_file();

                if let Some(ruta) = archivo {
                    let resultado = exportar_capas_compuestas(
                        &ruta,
                        self.documento.capas(),
                        self.config.fondo_lienzo.color_fondo(),
                        self.ultimo_tamano_lienzo,
                    );
                    self.documento.ultimo_mensaje = Some(match resultado {
                        Ok(()) => "Image exported".to_string(),
                        Err(err) => err,
                    });
                }
            }
            Message::RotarFotoIzquierda => {
                self.documento.rotar_imagen_izquierda();
            }
            Message::RotarFotoDerecha => {
                self.documento.rotar_imagen_derecha();
            }
            Message::VoltearFotoHorizontal => {
                self.documento.voltear_imagen_horizontal();
            }
            Message::VoltearFotoVertical => {
                self.documento.voltear_imagen_vertical();
            }
            Message::CambiarBrilloFoto(v) => {
                self.documento
                    .actualizar_ajustes_imagen(|aj| aj.brillo = v.clamp(-100.0, 100.0));
            }
            Message::CambiarContrasteFoto(v) => {
                self.documento
                    .actualizar_ajustes_imagen(|aj| aj.contraste = v.clamp(-100.0, 100.0));
            }
            Message::CambiarSaturacionFoto(v) => {
                self.documento
                    .actualizar_ajustes_imagen(|aj| aj.saturacion = v.clamp(-100.0, 100.0));
            }
            Message::CambiarTemperaturaFoto(v) => {
                self.documento
                    .actualizar_ajustes_imagen(|aj| aj.temperatura = v.clamp(-100.0, 100.0));
            }
            Message::CambiarDesenfoqueFoto(v) => {
                self.documento
                    .actualizar_ajustes_imagen(|aj| aj.desenfoque = v.min(6));
            }
            Message::CambiarFiltroFoto(filtro) => {
                self.documento.cambiar_filtro_imagen(filtro);
            }
            Message::RestablecerAjustesFoto => {
                self.documento.restablecer_ajustes_imagen();
            }
            Message::IniciarRecorte(x, y) => {
                self.documento.recorte_activo = Some(RecorteNormalizado {
                    x0: x,
                    y0: y,
                    x1: x,
                    y1: y,
                });
            }
            Message::ActualizarRecorte(x, y) => {
                if let Some(recorte) = &mut self.documento.recorte_activo {
                    recorte.x1 = x;
                    recorte.y1 = y;
                }
            }
            Message::AplicarRecorte => {
                if self.documento.aplicar_recorte_activo() {
                    self.config.herramienta = Herramienta::Dibujar;
                }
            }
            Message::CancelarRecorte => {
                self.documento.recorte_activo = None;
            }
            Message::PanelClic(pane) => {
                self.panel_enfocado = Some(pane);
            }
            Message::PanelArrastrado(pane_grid::DragEvent::Dropped { pane, target }) => {
                self.panes.drop(pane, target);
                self.panel_enfocado = Some(pane);
            }
            Message::PanelArrastrado(_) => {}
            Message::PanelRedimensionado(pane_grid::ResizeEvent { split, ratio }) => {
                self.panes.resize(split, ratio.clamp(0.14, 0.86));
            }
            Message::DividirPanel(axis, pane) => {
                let nuevo_tipo = self
                    .panes
                    .get(pane)
                    .map(|p| p.tipo.siguiente_al_dividir())
                    .unwrap_or(TipoPanel::Propiedades);

                if let Some((nuevo_pane, _)) =
                    self.panes.split(axis, pane, PanelVentana::new(nuevo_tipo))
                {
                    self.panel_enfocado = Some(nuevo_pane);
                }
            }
            Message::AlternarMaximizar(pane) => {
                if self.panes.maximized() == Some(pane) {
                    self.panes.restore();
                } else {
                    self.panes.maximize(pane);
                }
                self.panel_enfocado = Some(pane);
            }
            Message::CerrarPanel(pane) => {
                if self.panes.len() > 1
                    && let Some((_, hermano)) = self.panes.close(pane)
                {
                    self.panel_enfocado = Some(hermano);
                }
            }
            Message::AbrirPanel(tipo) => {
                self.abrir_o_enfocar_panel(tipo);
            }
            Message::AlternarPanel(tipo) => {
                let existente = self
                    .panes
                    .iter()
                    .find(|(_, p)| p.tipo == tipo)
                    .map(|(&pane, _)| pane);

                if let Some(pane) = existente {
                    if self.panes.len() > 1 {
                        if let Some((_, hermano)) = self.panes.close(pane) {
                            self.panel_enfocado = Some(hermano);
                        }
                    } else {
                        self.panel_enfocado = Some(pane);
                    }
                } else {
                    self.abrir_o_enfocar_panel(tipo);
                }
            }
            Message::RestablecerVentanas => {
                self.panes = distribucion_inicial();
                self.panel_enfocado = self
                    .panes
                    .iter()
                    .find(|(_, p)| p.tipo == TipoPanel::Lienzo)
                    .map(|(&pane, _)| pane);
            }
            Message::EventoTeclado(keyboard::Event::KeyPressed { key, modifiers, .. }) => {
                if let keyboard::Key::Character(caracter) = key {
                    match caracter.to_lowercase().as_str() {
                        "v" if !modifiers.control() => {
                            self.config.herramienta = Herramienta::Mover;
                            self.documento.recorte_activo = None;
                        }
                        "m" if !modifiers.control() => {
                            self.config.herramienta = Herramienta::Seleccionar;
                            self.documento.recorte_activo = None;
                        }
                        "b" if !modifiers.control() => {
                            self.config.herramienta = Herramienta::Dibujar;
                            self.documento.recorte_activo = None;
                        }
                        "e" if !modifiers.control() => {
                            self.config.herramienta = Herramienta::Borrar;
                            self.documento.recorte_activo = None;
                        }
                        "g" if !modifiers.control() => {
                            self.config.herramienta = Herramienta::Rellenar;
                            self.documento.recorte_activo = None;
                        }
                        "i" if !modifiers.control() => {
                            self.config.herramienta = Herramienta::Cuentagotas;
                            self.documento.recorte_activo = None;
                        }
                        "c" if !modifiers.control() => {
                            self.config.herramienta = Herramienta::Recortar;
                        }
                        "[" => {
                            self.config.ajustar_tamano(-2.0);
                        }
                        "]" => {
                            self.config.ajustar_tamano(2.0);
                        }
                        "z" if modifiers.control() => {
                            let _ = self.documento.deshacer();
                        }
                        "d" if modifiers.control() => {
                            self.documento.seleccion = None;
                        }
                        "j" if modifiers.control() => {
                            if self
                                .documento
                                .copiar_seleccion_a_nueva_capa(modifiers.shift())
                            {
                                self.config.herramienta = Herramienta::Mover;
                            }
                        }
                        "e" if modifiers.control() => {
                            let _ = self.documento.fusionar_hacia_abajo();
                        }
                        "o" if modifiers.control() => {
                            self.update(Message::AbrirFotoDialogo);
                        }
                        "s" if modifiers.control() => {
                            self.update(Message::ExportarImagenDialogo);
                        }
                        _ => {}
                    }
                } else if matches!(
                    key,
                    keyboard::Key::Named(key::Named::Delete | key::Named::Backspace)
                ) && self.documento.seleccion.is_some()
                {
                    let _ = self.documento.eliminar_seleccion();
                } else if key == keyboard::Key::Named(key::Named::Enter)
                    && self.documento.recorte_activo.is_some()
                {
                    if self.documento.aplicar_recorte_activo() {
                        self.config.herramienta = Herramienta::Dibujar;
                    }
                } else if key == keyboard::Key::Named(key::Named::Escape) {
                    if self.documento.recorte_activo.is_some() {
                        self.documento.recorte_activo = None;
                    } else if self.documento.seleccion.is_some() {
                        self.documento.seleccion = None;
                    } else {
                        self.panes.restore();
                    }
                }
            }
            Message::EventoTeclado(_) => {}
        }
    }

    fn abrir_o_enfocar_panel(&mut self, tipo: TipoPanel) {
        let pane_existente = self
            .panes
            .iter()
            .find(|(_, p)| p.tipo == tipo)
            .map(|(&pane, _)| pane);

        if let Some(pane_existente) = pane_existente {
            self.panes.restore();
            self.panel_enfocado = Some(pane_existente);
        } else {
            let objetivo = self
                .panel_enfocado
                .or_else(|| self.panes.iter().next().map(|(&p, _)| p));

            if let Some(objetivo) = objetivo {
                let eje = match tipo {
                    TipoPanel::Lienzo | TipoPanel::Foto | TipoPanel::Propiedades => {
                        pane_grid::Axis::Vertical
                    }
                    TipoPanel::Capas | TipoPanel::Espacio => pane_grid::Axis::Horizontal,
                };
                if let Some((nuevo_pane, _)) =
                    self.panes.split(eje, objetivo, PanelVentana::new(tipo))
                {
                    self.panel_enfocado = Some(nuevo_pane);
                }
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let foto_abierto = self.panes.iter().any(|(_, p)| p.tipo == TipoPanel::Foto);
        let propiedades_abierto = self
            .panes
            .iter()
            .any(|(_, p)| p.tipo == TipoPanel::Propiedades);
        let capas_abierto = self.panes.iter().any(|(_, p)| p.tipo == TipoPanel::Capas);
        let estudio_abierto = self.panes.iter().any(|(_, p)| p.tipo == TipoPanel::Espacio);

        let barra_izquierda = barra_herramientas::vista(
            &self.config,
            self.documento.puede_deshacer(),
            self.documento.capa_activa_tiene_contenido(),
            foto_abierto,
            propiedades_abierto,
            capas_abierto,
            estudio_abierto,
        );

        let total_ventanas = self.panes.len();

        let cuadricula = pane_grid(&self.panes, |pane, estado_panel, maximizado| {
            let enfocado = self.panel_enfocado == Some(pane);
            let contenido = match estado_panel.tipo {
                TipoPanel::Lienzo => paneles::lienzo::vista(&self.documento, &self.config),
                TipoPanel::Foto => paneles::foto::vista(&self.documento, self.config.herramienta),
                TipoPanel::Propiedades => paneles::propiedades::vista(&self.config),
                TipoPanel::Capas => paneles::capas::vista(&self.documento),
                TipoPanel::Espacio => paneles::espacio::vista(&self.documento, total_ventanas),
            };

            let titulo = row![
                icono(
                    estado_panel.tipo.icono(),
                    12.0,
                    if enfocado {
                        tema::TEXTO_PRIMARIO
                    } else {
                        tema::TEXTO_SECUNDARIO
                    },
                ),
                text(estado_panel.tipo.titulo())
                    .size(11)
                    .color(if enfocado {
                        tema::TEXTO_PRIMARIO
                    } else {
                        tema::TEXTO_SECUNDARIO
                    }),
            ]
            .spacing(6)
            .align_y(Center);

            let barra_titulo = pane_grid::TitleBar::new(titulo)
                .controls(controles_ventana(pane, maximizado, total_ventanas > 1))
                .padding([5, 8])
                .always_show_controls()
                .style(tema::cabecera_panel(enfocado));

            pane_grid::Content::new(contenido)
                .title_bar(barra_titulo)
                .style(tema::contenedor_panel(enfocado))
        })
        .width(Fill)
        .height(Fill)
        .spacing(1)
        .min_size(140.0)
        .on_click(Message::PanelClic)
        .on_drag(Message::PanelArrastrado)
        .on_resize(6, Message::PanelRedimensionado)
        .style(tema::cuadricula_paneles);

        container(
            row![barra_izquierda, cuadricula]
                .spacing(1)
                .width(Fill)
                .height(Fill),
        )
        .padding(0)
        .width(Fill)
        .height(Fill)
        .style(tema::contenedor_raiz)
        .into()
    }
}

fn controles_ventana<'a>(
    pane: pane_grid::Pane,
    maximizado: bool,
    puede_cerrar: bool,
) -> pane_grid::Controls<'a, Message> {
    let completos = row![
        micro_boton_ventana(
            TipoIcono::DividirVertical,
            "Split Vertically",
            false,
            Some(Message::DividirPanel(pane_grid::Axis::Vertical, pane)),
        ),
        micro_boton_ventana(
            TipoIcono::DividirHorizontal,
            "Split Horizontally",
            false,
            Some(Message::DividirPanel(pane_grid::Axis::Horizontal, pane)),
        ),
        micro_boton_ventana(
            if maximizado {
                TipoIcono::Restaurar
            } else {
                TipoIcono::Maximizar
            },
            if maximizado { "Restore" } else { "Maximize" },
            false,
            Some(Message::AlternarMaximizar(pane)),
        ),
        micro_boton_ventana(
            TipoIcono::Cerrar,
            "Close Panel",
            !puede_cerrar,
            if puede_cerrar {
                Some(Message::CerrarPanel(pane))
            } else {
                None
            },
        ),
    ]
    .spacing(2)
    .align_y(Center);

    let compactos = row![
        micro_boton_ventana(
            if maximizado {
                TipoIcono::Restaurar
            } else {
                TipoIcono::Maximizar
            },
            if maximizado { "Restore" } else { "Maximize" },
            false,
            Some(Message::AlternarMaximizar(pane)),
        ),
        micro_boton_ventana(
            TipoIcono::Cerrar,
            "Close Panel",
            !puede_cerrar,
            if puede_cerrar {
                Some(Message::CerrarPanel(pane))
            } else {
                None
            },
        ),
    ]
    .spacing(2)
    .align_y(Center);

    pane_grid::Controls::dynamic(completos, compactos)
}

fn micro_boton_ventana<'a>(
    tipo_icono: TipoIcono,
    etiqueta: &'static str,
    deshabilitado: bool,
    mensaje: Option<Message>,
) -> Element<'a, Message> {
    let color = if deshabilitado {
        tema::TEXTO_TENUE
    } else {
        tema::TEXTO_SECUNDARIO
    };

    let mut boton = button(
        container(icono(tipo_icono, 12.0, color))
            .width(Length::Fixed(20.0))
            .height(Length::Fixed(20.0))
            .center_x(Length::Fixed(20.0))
            .center_y(Length::Fixed(20.0)),
    )
    .padding(0)
    .style(tema::boton_icono(deshabilitado));

    if let Some(msg) = mensaje {
        boton = boton.on_press(msg);
    }

    tooltip(
        boton,
        container(text(etiqueta).size(11))
            .padding([3, 6])
            .style(tema::contenedor_tooltip),
        tooltip::Position::Bottom,
    )
    .gap(5)
    .into()
}
