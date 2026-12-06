use iced::widget::{button, column, container, rule, space, text, tooltip};
use iced::{Center, Element, Fill, Length, Padding};

use crate::app::panel::TipoPanel;
use crate::app::Message;
use crate::engine::herramienta::{ConfigPincel, Herramienta};
use crate::ui::iconos::{icono, TipoIcono};
use crate::ui::tema;

// Compact Photoshop-style left vertical tool rail
pub fn vista<'a>(
    config: &ConfigPincel,
    puede_deshacer: bool,
    capa_tiene_contenido: bool,
    foto_abierto: bool,
    propiedades_abierto: bool,
    capas_abierto: bool,
    estudio_abierto: bool,
) -> Element<'a, Message> {
    let color_activo = config.color.rgb.a_color(1.0);

    // Core Photoshop tools in standard vertical order
    let btn_mover = boton_barra(
        TipoIcono::Mover,
        "Move (V)",
        config.herramienta == Herramienta::Mover,
        false,
        Some(Message::SeleccionarHerramienta(Herramienta::Mover)),
    );

    let btn_seleccionar = boton_barra(
        TipoIcono::Seleccionar,
        "Marquee Select (M)",
        config.herramienta == Herramienta::Seleccionar,
        false,
        Some(Message::SeleccionarHerramienta(Herramienta::Seleccionar)),
    );

    let btn_dibujar = boton_barra(
        TipoIcono::Pincel,
        "Brush (B)",
        config.herramienta == Herramienta::Dibujar,
        false,
        Some(Message::SeleccionarHerramienta(Herramienta::Dibujar)),
    );

    let btn_borrar = boton_barra(
        TipoIcono::Borrador,
        "Eraser (E)",
        config.herramienta == Herramienta::Borrar,
        false,
        Some(Message::SeleccionarHerramienta(Herramienta::Borrar)),
    );

    let btn_rellenar = boton_barra(
        TipoIcono::Rellenar,
        "Paint Bucket / Fill (G)",
        config.herramienta == Herramienta::Rellenar,
        false,
        Some(Message::SeleccionarHerramienta(Herramienta::Rellenar)),
    );

    let btn_cuentagotas = boton_barra(
        TipoIcono::Cuentagotas,
        "Eyedropper (I)",
        config.herramienta == Herramienta::Cuentagotas,
        false,
        Some(Message::SeleccionarHerramienta(Herramienta::Cuentagotas)),
    );

    let btn_recortar = boton_barra(
        TipoIcono::Recortar,
        "Crop (C)",
        config.herramienta == Herramienta::Recortar,
        false,
        Some(Message::SeleccionarHerramienta(Herramienta::Recortar)),
    );

    // File & history actions
    let btn_abrir = boton_barra(
        TipoIcono::AbrirArchivo,
        "Open Image as Layer (Ctrl+O)",
        false,
        false,
        Some(Message::AbrirFotoDialogo),
    );

    let btn_exportar = boton_barra(
        TipoIcono::GuardarArchivo,
        "Export Image (Ctrl+S)",
        false,
        false,
        Some(Message::ExportarImagenDialogo),
    );

    let btn_deshacer = boton_barra(
        TipoIcono::Deshacer,
        "Undo (Ctrl+Z)",
        false,
        !puede_deshacer,
        if puede_deshacer {
            Some(Message::Deshacer)
        } else {
            None
        },
    );

    let btn_limpiar = boton_barra(
        TipoIcono::Limpiar,
        "Clear Active Layer",
        false,
        !capa_tiene_contenido,
        if capa_tiene_contenido {
            Some(Message::LimpiarLienzo)
        } else {
            None
        },
    );

    // Dockable window toggles (Studio starts disabled by default)
    let btn_foto = boton_barra(
        TipoIcono::Foto,
        "Photo Panel",
        foto_abierto,
        false,
        Some(Message::AlternarPanel(TipoPanel::Foto)),
    );

    let btn_propiedades = boton_barra(
        TipoIcono::Propiedades,
        "Color & Brush",
        propiedades_abierto,
        false,
        Some(Message::AlternarPanel(TipoPanel::Propiedades)),
    );

    let btn_capas = boton_barra(
        TipoIcono::Capas,
        "Layers",
        capas_abierto,
        false,
        Some(Message::AlternarPanel(TipoPanel::Capas)),
    );

    let btn_estudio = boton_barra(
        TipoIcono::Estudio,
        if estudio_abierto {
            "Hide Studio"
        } else {
            "Show Studio"
        },
        estudio_abierto,
        false,
        Some(Message::AlternarPanel(TipoPanel::Espacio)),
    );

    let btn_restablecer = boton_barra(
        TipoIcono::Restablecer,
        "Reset Layout",
        false,
        false,
        Some(Message::RestablecerVentanas),
    );

    // Foreground color swatch at bottom of the tool rail
    let muestra_color = tooltip(
        container(
            container(space())
                .width(Length::Fixed(22.0))
                .height(Length::Fixed(22.0))
                .style(move |_theme| iced::widget::container::Style {
                    background: Some(iced::Background::Color(color_activo)),
                    border: iced::Border {
                        color: tema::BORDE_ACTIVO,
                        width: 1.0,
                        radius: 2.0.into(),
                    },
                    ..Default::default()
                }),
        )
        .width(Length::Fixed(32.0))
        .height(Length::Fixed(28.0))
        .center_x(Length::Fixed(32.0))
        .center_y(Length::Fixed(28.0)),
        container(text(config.color.rgb.a_hex()).size(11))
            .padding([4, 7])
            .style(tema::contenedor_tooltip),
        tooltip::Position::Right,
    )
    .gap(6);

    let contenido = column![
        btn_mover,
        btn_seleccionar,
        btn_dibujar,
        btn_borrar,
        btn_rellenar,
        btn_cuentagotas,
        btn_recortar,
        rule::horizontal(1).style(tema::separador),
        btn_abrir,
        btn_exportar,
        btn_deshacer,
        btn_limpiar,
        space().height(Fill),
        rule::horizontal(1).style(tema::separador),
        btn_foto,
        btn_propiedades,
        btn_capas,
        btn_estudio,
        btn_restablecer,
        rule::horizontal(1).style(tema::separador),
        muestra_color,
    ]
    .spacing(3)
    .align_x(Center)
    .padding(Padding {
        top: 6.0,
        right: 4.0,
        bottom: 6.0,
        left: 4.0,
    });

    container(contenido)
        .width(Length::Fixed(44.0))
        .height(Fill)
        .style(tema::contenedor_barra_izquierda)
        .into()
}

fn boton_barra<'a>(
    tipo_icono: TipoIcono,
    etiqueta: &'static str,
    activo: bool,
    deshabilitado: bool,
    mensaje: Option<Message>,
) -> Element<'a, Message> {
    let color_icono = if deshabilitado {
        tema::TEXTO_TENUE
    } else if activo {
        tema::TEXTO_PRIMARIO
    } else {
        tema::TEXTO_SECUNDARIO
    };

    let mut boton = button(
        container(icono(tipo_icono, 15.0, color_icono))
            .width(Length::Fixed(34.0))
            .height(Length::Fixed(28.0))
            .center_x(Length::Fixed(34.0))
            .center_y(Length::Fixed(28.0)),
    )
    .padding(0);

    boton = if deshabilitado {
        boton.style(tema::boton_icono(true))
    } else {
        boton.style(tema::boton_herramienta(activo))
    };

    if let Some(msg) = mensaje {
        boton = boton.on_press(msg);
    }

    tooltip(
        boton,
        container(text(etiqueta).size(11))
            .padding([4, 7])
            .style(tema::contenedor_tooltip),
        tooltip::Position::Right,
    )
    .gap(6)
    .into()
}
