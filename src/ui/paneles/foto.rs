use iced::widget::{button, column, container, row, rule, scrollable, slider, space, text};
use iced::{Center, Element, Fill};

use crate::app::Message;
use crate::engine::herramienta::Herramienta;
use crate::engine::raster::FiltroFoto;
use crate::engine::vector::DocumentoVectorial;
use crate::ui::tema;

// Dockable Photo & Selection panel operating on the active layer's image and marquee selection
pub fn vista<'a>(
    documento: &'a DocumentoVectorial,
    herramienta: Herramienta,
) -> Element<'a, Message> {
    let imagen = documento.imagen_activa();
    let indice_activo = documento.indice_capa_activa();

    // File buttons: Open as new layer, Place in active layer, Export composite
    let botones_archivo = column![
        row![
            button(
                container(text("Open as Layer").size(11))
                    .width(Fill)
                    .center_x(Fill)
            )
            .width(Fill)
            .padding([5, 5])
            .style(tema::boton_plano(false))
            .on_press(Message::AbrirFotoDialogo),
            button(
                container(text("Place in Layer").size(11))
                    .width(Fill)
                    .center_x(Fill)
            )
            .width(Fill)
            .padding([5, 5])
            .style(tema::boton_plano(false))
            .on_press(Message::ColocarFotoEnCapaActivaDialogo),
        ]
        .spacing(5),
        button(
            container(text("Export Image (PNG / JPG)").size(11))
                .width(Fill)
                .center_x(Fill)
        )
        .width(Fill)
        .padding([5, 6])
        .style(tema::boton_plano(false))
        .on_press(Message::ExportarImagenDialogo),
    ]
    .spacing(5);

    let mut contenido = column![botones_archivo].spacing(10).padding(10);

    if let Some(aviso) = &documento.ultimo_mensaje {
        contenido = contenido.push(text(aviso).size(11).color(tema::TEXTO_SECUNDARIO));
    }

    // Selection actions block (shown whenever a marquee selection is active)
    if let Some(sel) = documento.seleccion
        && sel.width > 2.0
        && sel.height > 2.0
    {
        let mut acciones_sel = column![
            rule::horizontal(1).style(tema::separador),
            row![
                text("Selection").size(11).color(tema::TEXTO_SECUNDARIO),
                space().width(Fill),
                text(format!("{:.0} × {:.0} px", sel.width, sel.height))
                    .size(10)
                    .color(tema::TEXTO_TENUE),
            ],
            row![
                boton_compacto("Copy to Layer", Message::CopiarSeleccionANuevaCapa),
                boton_compacto("Cut to Layer", Message::CortarSeleccionANuevaCapa),
            ]
            .spacing(4),
            row![
                boton_compacto("Delete Area", Message::EliminarSeleccion),
                boton_compacto("Fill Area", Message::RellenarSeleccion),
            ]
            .spacing(4),
        ]
        .spacing(5);

        let mut fila_extra = row![].spacing(4);
        if imagen.is_some() {
            fila_extra = fila_extra.push(boton_compacto(
                "Crop to Sel.",
                Message::RecortarASeleccion,
            ));
        }
        fila_extra = fila_extra.push(boton_compacto("Deselect", Message::Deseleccionar));
        acciones_sel = acciones_sel.push(fila_extra);

        contenido = contenido.push(acciones_sel);
    }

    let Some(img) = imagen else {
        contenido = contenido.push(rule::horizontal(1).style(tema::separador));
        contenido = contenido.push(
            text("No image on the active layer.\nUse \"Open as Layer\" to import a photo into its own layer, or \"Place in Layer\" to attach it to the selected layer.")
                .size(11)
                .color(tema::TEXTO_TENUE),
        );
        return scrollable(contenido).width(Fill).height(Fill).into();
    };

    // Active layer image metadata & remove action
    let info_archivo = column![
        rule::horizontal(1).style(tema::separador),
        row![
            text(&img.nombre_archivo)
                .size(12)
                .color(tema::TEXTO_PRIMARIO),
            space().width(Fill),
            text(format!("{} × {}", img.base.ancho, img.base.alto))
                .size(11)
                .color(tema::TEXTO_TENUE),
        ]
        .align_y(Center),
        button(
            container(text("Remove Image from Layer").size(11))
                .width(Fill)
                .center_x(Fill)
        )
        .width(Fill)
        .padding([4, 6])
        .style(tema::boton_plano(true))
        .on_press(Message::QuitarImagenCapaActiva),
    ]
    .spacing(6);

    contenido = contenido.push(info_archivo);

    // Move image to another existing layer
    let destinos: Vec<(usize, &str)> = documento
        .capas()
        .iter()
        .enumerate()
        .rev()
        .filter(|(idx, capa)| *idx != indice_activo && capa.es_editable())
        .map(|(idx, capa)| (idx, capa.nombre.as_str()))
        .collect();

    if !destinos.is_empty() {
        let mut bloque_mover = column![
            text("Move image to existing layer")
                .size(11)
                .color(tema::TEXTO_SECUNDARIO),
        ]
        .spacing(4);

        for par in destinos.chunks(2) {
            let mut fila = row![].spacing(4);
            for &(idx, nombre) in par {
                fila = fila.push(
                    button(
                        container(text(format!("-> {nombre}")).size(10))
                            .width(Fill)
                            .center_x(Fill),
                    )
                    .width(Fill)
                    .padding([4, 5])
                    .style(tema::boton_plano(false))
                    .on_press(Message::MoverImagenACapa(idx)),
                );
            }
            bloque_mover = bloque_mover.push(fila);
        }

        contenido = contenido.push(bloque_mover);
    }

    // Inline crop confirmation
    if let Some(recorte) = documento.recorte_activo
        && recorte.es_valido()
    {
        let barra_recorte = column![
            rule::horizontal(1).style(tema::separador),
            text("Crop area ready").size(11).color(tema::TEXTO_SECUNDARIO),
            row![
                button(
                    container(text("Apply Crop").size(11))
                        .width(Fill)
                        .center_x(Fill)
                )
                .width(Fill)
                .padding([5, 6])
                .style(tema::boton_pestana(true))
                .on_press(Message::AplicarRecorte),
                button(container(text("Cancel").size(11)).width(Fill).center_x(Fill))
                    .width(Fill)
                    .padding([5, 6])
                    .style(tema::boton_plano(false))
                    .on_press(Message::CancelarRecorte),
            ]
            .spacing(6),
        ]
        .spacing(6);
        contenido = contenido.push(barra_recorte);
    }

    // Geometric transforms & crop shortcut
    let seccion_transformar = column![
        text("Transform").size(11).color(tema::TEXTO_SECUNDARIO),
        row![
            boton_compacto("-90°", Message::RotarFotoIzquierda),
            boton_compacto("+90°", Message::RotarFotoDerecha),
            boton_compacto("Flip H", Message::VoltearFotoHorizontal),
            boton_compacto("Flip V", Message::VoltearFotoVertical),
        ]
        .spacing(4),
        button(container(text("Crop Tool (C)").size(11)).width(Fill).center_x(Fill))
            .width(Fill)
            .padding([4, 6])
            .style(tema::boton_pestana(herramienta == Herramienta::Recortar))
            .on_press(Message::SeleccionarHerramienta(Herramienta::Recortar)),
    ]
    .spacing(6);

    // Non-destructive light & color adjustments
    let aj = &img.ajustes;
    let seccion_ajustes = column![
        text("Adjustments").size(11).color(tema::TEXTO_SECUNDARIO),
        fila_ajuste(
            "Brightness",
            format!("{:+.0}", aj.brillo),
            slider(-100.0..=100.0, aj.brillo, Message::CambiarBrilloFoto)
                .step(1.0_f32)
                .style(tema::deslizador_plano(tema::ACENTO_SELECCION))
                .into(),
        ),
        fila_ajuste(
            "Contrast",
            format!("{:+.0}", aj.contraste),
            slider(-100.0..=100.0, aj.contraste, Message::CambiarContrasteFoto)
                .step(1.0_f32)
                .style(tema::deslizador_plano(tema::ACENTO_SELECCION))
                .into(),
        ),
        fila_ajuste(
            "Saturation",
            format!("{:+.0}", aj.saturacion),
            slider(-100.0..=100.0, aj.saturacion, Message::CambiarSaturacionFoto)
                .step(1.0_f32)
                .style(tema::deslizador_plano(tema::ACENTO_SELECCION))
                .into(),
        ),
        fila_ajuste(
            "Temperature",
            format!("{:+.0}", aj.temperatura),
            slider(-100.0..=100.0, aj.temperatura, Message::CambiarTemperaturaFoto)
                .step(1.0_f32)
                .style(tema::deslizador_plano(tema::ACENTO_SELECCION))
                .into(),
        ),
        fila_ajuste(
            "Blur",
            format!("{} px", aj.desenfoque),
            slider(0..=6, aj.desenfoque, Message::CambiarDesenfoqueFoto)
                .style(tema::deslizador_plano(tema::ACENTO_SELECCION))
                .into(),
        ),
    ]
    .spacing(6);

    // Quick filters
    let seccion_filtros = column![
        text("Filters").size(11).color(tema::TEXTO_SECUNDARIO),
        row![
            boton_filtro(FiltroFoto::Ninguno, aj.filtro),
            boton_filtro(FiltroFoto::BlancoYNegro, aj.filtro),
            boton_filtro(FiltroFoto::Sepia, aj.filtro),
        ]
        .spacing(4),
        row![
            boton_filtro(FiltroFoto::Invertir, aj.filtro),
            boton_filtro(FiltroFoto::AltoContraste, aj.filtro),
            boton_filtro(FiltroFoto::Frio, aj.filtro),
        ]
        .spacing(4),
    ]
    .spacing(5);

    let btn_reset = button(
        container(text("Reset Adjustments").size(11))
            .width(Fill)
            .center_x(Fill),
    )
    .width(Fill)
    .padding([5, 6])
    .style(tema::boton_plano(false))
    .on_press(Message::RestablecerAjustesFoto);

    contenido = contenido
        .push(rule::horizontal(1).style(tema::separador))
        .push(seccion_transformar)
        .push(rule::horizontal(1).style(tema::separador))
        .push(seccion_ajustes)
        .push(rule::horizontal(1).style(tema::separador))
        .push(seccion_filtros)
        .push(btn_reset);

    scrollable(contenido).width(Fill).height(Fill).into()
}

fn boton_compacto<'a>(etiqueta: &'static str, mensaje: Message) -> Element<'a, Message> {
    button(container(text(etiqueta).size(10)).width(Fill).center_x(Fill))
        .width(Fill)
        .padding([4, 3])
        .style(tema::boton_plano(false))
        .on_press(mensaje)
        .into()
}

fn boton_filtro<'a>(filtro: FiltroFoto, activo: FiltroFoto) -> Element<'a, Message> {
    button(
        container(text(filtro.nombre()).size(10))
            .width(Fill)
            .center_x(Fill),
    )
    .width(Fill)
    .padding([4, 4])
    .style(tema::boton_pestana(filtro == activo))
    .on_press(Message::CambiarFiltroFoto(filtro))
    .into()
}

fn fila_ajuste<'a>(
    etiqueta: &'static str,
    valor: String,
    control: Element<'a, Message>,
) -> Element<'a, Message> {
    column![
        row![
            text(etiqueta).size(11).color(tema::TEXTO_SECUNDARIO),
            space().width(Fill),
            text(valor).size(11).color(tema::TEXTO_PRIMARIO),
        ],
        control,
    ]
    .spacing(3)
    .into()
}
