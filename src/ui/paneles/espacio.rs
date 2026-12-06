use iced::widget::{button, column, container, row, rule, scrollable, space, text};
use iced::{Element, Fill};

use crate::app::panel::TipoPanel;
use crate::app::Message;
use crate::engine::vector::DocumentoVectorial;
use crate::ui::tema;

// Optional Studio info & layout panel (disabled by default)
pub fn vista<'a>(documento: &DocumentoVectorial, cantidad_ventanas: usize) -> Element<'a, Message> {
    let info = column![
        fila_dato("Image Layers", documento.cantidad_imagenes().to_string()),
        fila_dato("Total Layers", documento.capas().len().to_string()),
        fila_dato("Total Strokes", documento.cantidad_trazos().to_string()),
        fila_dato("Vertices", documento.cantidad_puntos().to_string()),
        fila_dato("Open Panels", cantidad_ventanas.to_string()),
    ]
    .spacing(5);

    let ventanas = column![
        text("Dockable Panels").size(11).color(tema::TEXTO_SECUNDARIO),
        row![
            button(container(text("+ Canvas").size(11)).width(Fill).center_x(Fill))
                .width(Fill)
                .padding([5, 6])
                .style(tema::boton_plano(false))
                .on_press(Message::AbrirPanel(TipoPanel::Lienzo)),
            button(container(text("+ Photo").size(11)).width(Fill).center_x(Fill))
                .width(Fill)
                .padding([5, 6])
                .style(tema::boton_plano(false))
                .on_press(Message::AbrirPanel(TipoPanel::Foto)),
        ]
        .spacing(6),
        row![
            button(
                container(text("+ Color/Brush").size(11))
                    .width(Fill)
                    .center_x(Fill)
            )
            .width(Fill)
            .padding([5, 6])
            .style(tema::boton_plano(false))
            .on_press(Message::AbrirPanel(TipoPanel::Propiedades)),
            button(container(text("+ Layers").size(11)).width(Fill).center_x(Fill))
                .width(Fill)
                .padding([5, 6])
                .style(tema::boton_plano(false))
                .on_press(Message::AbrirPanel(TipoPanel::Capas)),
        ]
        .spacing(6),
        button(
            container(text("Reset Layout").size(11))
                .width(Fill)
                .center_x(Fill)
        )
        .width(Fill)
        .padding([5, 6])
        .style(tema::boton_plano(false))
        .on_press(Message::RestablecerVentanas),
    ]
    .spacing(6);

    let contenido = column![
        text("Document Info").size(11).color(tema::TEXTO_SECUNDARIO),
        info,
        rule::horizontal(1).style(tema::separador),
        ventanas,
    ]
    .spacing(10)
    .padding(10);

    scrollable(contenido).width(Fill).height(Fill).into()
}

fn fila_dato<'a>(etiqueta: &'static str, valor: String) -> Element<'a, Message> {
    row![
        text(etiqueta).size(12).color(tema::TEXTO_SECUNDARIO),
        space().width(Fill),
        text(valor).size(12).color(tema::TEXTO_PRIMARIO),
    ]
    .into()
}
