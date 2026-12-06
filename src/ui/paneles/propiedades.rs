use iced::widget::{button, column, container, row, rule, scrollable, slider, space, text, text_input};
use iced::{Center, Color, Element, Fill, Length};

use crate::app::Message;
use crate::engine::color::{CanalRgb, ColorRgb, ModoColor, PALETA_ESTUDIO};
use crate::engine::herramienta::{ConfigPincel, FondoLienzo, Herramienta};
use crate::ui::{disco_color, tema};

// Dockable Color (Wheel / RGB / Swatches + Recent) and Brush/Canvas settings panel
pub fn vista<'a>(config: &'a ConfigPincel) -> Element<'a, Message> {
    let estado_color = &config.color;
    let color_actual = estado_color.rgb.a_color(1.0);
    let es_borrador = config.herramienta == Herramienta::Borrar;

    let pestanas_color = row![
        pestana_modo("Wheel", estado_color.modo == ModoColor::Disco, ModoColor::Disco),
        pestana_modo("RGB", estado_color.modo == ModoColor::Rgb, ModoColor::Rgb),
        pestana_modo(
            "Swatches",
            estado_color.modo == ModoColor::Paleta,
            ModoColor::Paleta
        ),
    ]
    .spacing(4);

    let fila_resumen_color = row![
        container(space())
            .width(Length::Fixed(34.0))
            .height(Length::Fixed(24.0))
            .style(move |_theme| iced::widget::container::Style {
                background: Some(iced::Background::Color(color_actual)),
                border: iced::Border {
                    color: tema::BORDE_ACTIVO,
                    width: 1.0,
                    radius: 2.0.into(),
                },
                ..Default::default()
            }),
        text_input("#000000", &estado_color.entrada_hex)
            .on_input(Message::CambiarHexTexto)
            .size(12)
            .padding([4, 7])
            .width(Fill)
            .style(tema::entrada_compacta),
    ]
    .spacing(8)
    .align_y(Center);

    let cuerpo_color: Element<'a, Message> = match estado_color.modo {
        ModoColor::Disco => container(disco_color::vista(estado_color.hsv, 168.0))
            .width(Fill)
            .center_x(Fill)
            .into(),
        ModoColor::Rgb => column![
            fila_canal_rgb(
                "R",
                estado_color.rgb.r,
                &estado_color.entrada_r,
                Color::from_rgb8(0xC8, 0x4E, 0x4E),
                CanalRgb::R,
            ),
            fila_canal_rgb(
                "G",
                estado_color.rgb.g,
                &estado_color.entrada_g,
                Color::from_rgb8(0x4E, 0xA8, 0x62),
                CanalRgb::G,
            ),
            fila_canal_rgb(
                "B",
                estado_color.rgb.b,
                &estado_color.entrada_b,
                Color::from_rgb8(0x52, 0x82, 0xCC),
                CanalRgb::B,
            ),
        ]
        .spacing(8)
        .into(),
        ModoColor::Paleta => grilla_paleta(estado_color.rgb),
    };

    let mut fila_recientes = row![].spacing(4);
    for &rgb in &estado_color.recientes {
        let seleccionado = rgb == estado_color.rgb;
        fila_recientes = fila_recientes.push(
            button(space())
                .width(Length::Fixed(18.0))
                .height(Length::Fixed(18.0))
                .style(tema::boton_muestra_color(rgb.a_color(1.0), seleccionado))
                .on_press(Message::SeleccionarColorPaleta(rgb)),
        );
    }

    let seccion_recientes = column![
        text("Recent Colors").size(11).color(tema::TEXTO_SECUNDARIO),
        fila_recientes,
    ]
    .spacing(5);

    let rango_tamano = if es_borrador { 4.0..=80.0 } else { 1.0..=64.0 };
    let etiqueta_tamano = if es_borrador {
        "Eraser Size"
    } else {
        "Brush Size"
    };

    let seccion_pincel = column![
        row![
            text(etiqueta_tamano).size(11).color(tema::TEXTO_SECUNDARIO),
            space().width(Fill),
            text(format!("{:.0} px", config.tamano_activo()))
                .size(11)
                .color(tema::TEXTO_PRIMARIO),
        ],
        slider(rango_tamano, config.tamano_activo(), Message::CambiarTamano)
            .step(0.5_f32)
            .style(tema::deslizador_plano(tema::ACENTO_SELECCION)),
        row![
            text("Brush Opacity").size(11).color(tema::TEXTO_SECUNDARIO),
            space().width(Fill),
            text(format!("{:.0}%", config.opacidad * 100.0))
                .size(11)
                .color(tema::TEXTO_PRIMARIO),
        ],
        slider(0.05..=1.0, config.opacidad, Message::CambiarOpacidad)
            .step(0.05_f32)
            .style(tema::deslizador_plano(tema::ACENTO_SELECCION)),
    ]
    .spacing(6);

    let seccion_lienzo = column![
        text("Canvas").size(11).color(tema::TEXTO_SECUNDARIO),
        row![
            button(container(text("Paper").size(11)).width(Fill).center_x(Fill))
                .width(Fill)
                .padding([4, 6])
                .style(tema::boton_pestana(config.fondo_lienzo == FondoLienzo::Papel))
                .on_press(Message::CambiarFondo(FondoLienzo::Papel)),
            button(container(text("Dark").size(11)).width(Fill).center_x(Fill))
                .width(Fill)
                .padding([4, 6])
                .style(tema::boton_pestana(config.fondo_lienzo == FondoLienzo::Oscuro))
                .on_press(Message::CambiarFondo(FondoLienzo::Oscuro)),
            button(container(text("Grid").size(11)).width(Fill).center_x(Fill))
                .width(Fill)
                .padding([4, 6])
                .style(tema::boton_pestana(config.mostrar_cuadricula))
                .on_press(Message::AlternarCuadricula),
        ]
        .spacing(4),
    ]
    .spacing(6);

    let contenido = column![
        pestanas_color,
        fila_resumen_color,
        cuerpo_color,
        seccion_recientes,
        rule::horizontal(1).style(tema::separador),
        seccion_pincel,
        rule::horizontal(1).style(tema::separador),
        seccion_lienzo,
    ]
    .spacing(10)
    .padding(10);

    scrollable(contenido).width(Fill).height(Fill).into()
}

fn pestana_modo<'a>(etiqueta: &'static str, activo: bool, modo: ModoColor) -> Element<'a, Message> {
    button(container(text(etiqueta).size(11)).width(Fill).center_x(Fill))
        .width(Fill)
        .padding([4, 6])
        .style(tema::boton_pestana(activo))
        .on_press(Message::CambiarModoColor(modo))
        .into()
}

fn fila_canal_rgb<'a>(
    etiqueta: &'static str,
    valor: u8,
    texto: &'a str,
    color_riel: Color,
    canal: CanalRgb,
) -> Element<'a, Message> {
    row![
        text(etiqueta)
            .size(11)
            .color(tema::TEXTO_SECUNDARIO)
            .width(Length::Fixed(14.0)),
        slider(0..=255, valor, move |v| Message::CambiarCanalRgb(canal, v))
            .on_release(Message::ConfirmarColorActual)
            .style(tema::deslizador_plano(color_riel)),
        text_input("0", texto)
            .on_input(move |t| Message::CambiarTextoCanalRgb(canal, t))
            .on_submit(Message::ConfirmarColorActual)
            .size(11)
            .padding([3, 5])
            .width(Length::Fixed(40.0))
            .style(tema::entrada_compacta),
    ]
    .spacing(6)
    .align_y(Center)
    .into()
}

fn grilla_paleta<'a>(activo: ColorRgb) -> Element<'a, Message> {
    let mut grilla = column![].spacing(3);
    for fila_colores in PALETA_ESTUDIO.chunks(7) {
        let mut fila = row![].spacing(3);
        for &rgb in fila_colores {
            fila = fila.push(
                button(space())
                    .width(Fill)
                    .height(Length::Fixed(22.0))
                    .style(tema::boton_muestra_color(rgb.a_color(1.0), rgb == activo))
                    .on_press(Message::SeleccionarColorPaleta(rgb)),
            );
        }
        grilla = grilla.push(fila);
    }
    grilla.into()
}
