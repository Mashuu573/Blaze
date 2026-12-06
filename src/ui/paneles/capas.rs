use iced::widget::{
    button, column, container, row, rule, scrollable, slider, space, text, text_input, tooltip,
};
use iced::{Center, Element, Fill, Length};

use crate::app::Message;
use crate::engine::vector::DocumentoVectorial;
use crate::ui::iconos::{icono, TipoIcono};
use crate::ui::tema;

// Photoshop-style Layers panel with visibility, lock, opacity, image badges and merge/reorder controls
pub fn vista<'a>(documento: &'a DocumentoVectorial) -> Element<'a, Message> {
    let capa_actual = documento.capa_actual();
    let indice_activo = documento.indice_capa_activa();
    let total_capas = documento.capas().len();

    let cabecera_activa = column![
        text_input("Layer name", &capa_actual.nombre)
            .on_input(Message::RenombrarCapaActiva)
            .size(12)
            .padding([4, 7])
            .width(Fill)
            .style(tema::entrada_compacta),
        row![
            text("Opacity").size(11).color(tema::TEXTO_SECUNDARIO),
            slider(0.0..=1.0, capa_actual.opacidad, Message::CambiarOpacidadCapa)
                .step(0.05_f32)
                .style(tema::deslizador_plano(tema::ACENTO_SELECCION)),
            text(format!("{:.0}%", capa_actual.opacidad * 100.0))
                .size(11)
                .color(tema::TEXTO_PRIMARIO)
                .width(Length::Fixed(34.0)),
        ]
        .spacing(8)
        .align_y(Center),
    ]
    .spacing(6)
    .padding(8);

    // Layer stack ordered top-to-bottom
    let mut lista = column![].spacing(2).padding([4, 6]);
    for (indice, capa) in documento.capas().iter().enumerate().rev() {
        let es_activa = indice == indice_activo;

        let btn_visibilidad = button(
            container(icono(
                if capa.visible {
                    TipoIcono::Ojo
                } else {
                    TipoIcono::OjoOculto
                },
                14.0,
                if capa.visible {
                    tema::TEXTO_PRIMARIO
                } else {
                    tema::TEXTO_TENUE
                },
            ))
            .width(Length::Fixed(22.0))
            .height(Length::Fixed(22.0))
            .center_x(Length::Fixed(22.0))
            .center_y(Length::Fixed(22.0)),
        )
        .padding(0)
        .style(tema::boton_icono(false))
        .on_press(Message::AlternarVisibilidadCapa(indice));

        let btn_bloqueo = button(
            container(icono(
                TipoIcono::Candado,
                13.0,
                if capa.bloqueada {
                    tema::TEXTO_PRIMARIO
                } else {
                    tema::TEXTO_TENUE
                },
            ))
            .width(Length::Fixed(22.0))
            .height(Length::Fixed(22.0))
            .center_x(Length::Fixed(22.0))
            .center_y(Length::Fixed(22.0)),
        )
        .padding(0)
        .style(tema::boton_icono(false))
        .on_press(Message::AlternarBloqueoCapa(indice));

        let etiqueta_tipo = match (capa.imagen.is_some(), capa.trazos.len()) {
            (true, 0) => "IMG".to_string(),
            (true, n) => format!("IMG · {n}"),
            (false, n) => format!("{n}"),
        };

        let seleccion_nombre = button(
            row![
                text(&capa.nombre)
                    .size(12)
                    .color(if capa.visible {
                        tema::TEXTO_PRIMARIO
                    } else {
                        tema::TEXTO_TENUE
                    }),
                space().width(Fill),
                text(etiqueta_tipo).size(10).color(tema::TEXTO_TENUE),
            ]
            .align_y(Center),
        )
        .width(Fill)
        .padding([4, 4])
        .style(tema::boton_fila_transparente)
        .on_press(Message::SeleccionarCapa(indice));

        let fila = container(
            row![btn_visibilidad, seleccion_nombre, btn_bloqueo]
                .spacing(4)
                .align_y(Center),
        )
        .width(Fill)
        .padding([3, 4])
        .style(tema::fila_capa(es_activa));

        lista = lista.push(fila);
    }

    let puede_subir = indice_activo + 1 < total_capas;
    let puede_bajar = indice_activo > 0;
    let puede_fusionar = indice_activo > 0;
    let puede_eliminar = total_capas > 1;

    let pie_acciones = container(
        row![
            boton_pie_capa(TipoIcono::Mas, "New Layer", false, Some(Message::AgregarCapa)),
            boton_pie_capa(
                TipoIcono::Duplicar,
                "Duplicate Layer",
                false,
                Some(Message::DuplicarCapaActiva),
            ),
            boton_pie_capa(
                TipoIcono::Fusionar,
                "Merge Down (Ctrl+E)",
                !puede_fusionar,
                if puede_fusionar {
                    Some(Message::FusionarCapaAbajo)
                } else {
                    None
                },
            ),
            boton_pie_capa(
                TipoIcono::Arriba,
                "Move Up",
                !puede_subir,
                if puede_subir {
                    Some(Message::SubirCapaActiva)
                } else {
                    None
                },
            ),
            boton_pie_capa(
                TipoIcono::Abajo,
                "Move Down",
                !puede_bajar,
                if puede_bajar {
                    Some(Message::BajarCapaActiva)
                } else {
                    None
                },
            ),
            space().width(Fill),
            boton_pie_capa(
                TipoIcono::Limpiar,
                "Delete Layer",
                !puede_eliminar,
                if puede_eliminar {
                    Some(Message::EliminarCapaActiva)
                } else {
                    None
                },
            ),
        ]
        .spacing(3)
        .align_y(Center),
    )
    .width(Fill)
    .padding([4, 6])
    .style(tema::barra_pie);

    column![
        cabecera_activa,
        rule::horizontal(1).style(tema::separador),
        scrollable(lista).width(Fill).height(Fill),
        rule::horizontal(1).style(tema::separador),
        pie_acciones,
    ]
    .width(Fill)
    .height(Fill)
    .into()
}

fn boton_pie_capa<'a>(
    tipo_icono: TipoIcono,
    etiqueta: &'static str,
    deshabilitado: bool,
    mensaje: Option<Message>,
) -> Element<'a, Message> {
    let color = if deshabilitado {
        tema::TEXTO_TENUE
    } else {
        tema::TEXTO_PRIMARIO
    };

    let mut boton = button(
        container(icono(tipo_icono, 13.0, color))
            .width(Length::Fixed(24.0))
            .height(Length::Fixed(24.0))
            .center_x(Length::Fixed(24.0))
            .center_y(Length::Fixed(24.0)),
    )
    .padding(0)
    .style(tema::boton_icono(deshabilitado));

    if let Some(msg) = mensaje {
        boton = boton.on_press(msg);
    }

    tooltip(
        boton,
        container(text(etiqueta).size(11))
            .padding([4, 7])
            .style(tema::contenedor_tooltip),
        tooltip::Position::Top,
    )
    .gap(6)
    .into()
}
