use iced::theme::Palette;
use iced::widget::{button, container, pane_grid, rule, slider, text_input};
use iced::{Background, Border, Color, Theme};

// Paleta neutra de estación de trabajo gráfica (inspirada en Photoshop / Affinity / Blender)
// Sin sombras decorativas ni gradientes: jerarquía por planos mate y líneas de 1 px
pub const FONDO_SEPARADOR: Color = Color::from_rgb8(0x14, 0x14, 0x16);
pub const SUPERFICIE_BARRA: Color = Color::from_rgb8(0x24, 0x24, 0x27);
pub const SUPERFICIE_PANEL: Color = Color::from_rgb8(0x21, 0x21, 0x24);
pub const SUPERFICIE_CABECERA: Color = Color::from_rgb8(0x2A, 0x2A, 0x2E);
pub const SUPERFICIE_CABECERA_ACTIVA: Color = Color::from_rgb8(0x30, 0x30, 0x36);
pub const SUPERFICIE_CONTROL: Color = Color::from_rgb8(0x2D, 0x2D, 0x32);
pub const SUPERFICIE_CONTROL_HOVER: Color = Color::from_rgb8(0x38, 0x38, 0x3F);
pub const SUPERFICIE_ACTIVA: Color = Color::from_rgb8(0x3E, 0x3F, 0x47);
pub const SUPERFICIE_ENTRADA: Color = Color::from_rgb8(0x1A, 0x1A, 0x1D);

pub const BORDE_SUTIL: Color = Color::from_rgb8(0x36, 0x36, 0x3C);
pub const BORDE_ACTIVO: Color = Color::from_rgb8(0x52, 0x54, 0x5E);
pub const LINEA_DIVISION: Color = Color::from_rgb8(0x18, 0x18, 0x1B);

pub const TEXTO_PRIMARIO: Color = Color::from_rgb8(0xE6, 0xE6, 0xE8);
pub const TEXTO_SECUNDARIO: Color = Color::from_rgb8(0x9E, 0xA0, 0xA8);
pub const TEXTO_TENUE: Color = Color::from_rgb8(0x6E, 0x70, 0x78);

// Acento sobrio de selección (gris acero luminoso / azul pizarra discreto)
pub const ACENTO_SELECCION: Color = Color::from_rgb8(0x6B, 0x8A, 0xB8);
pub const ACENTO_PELIGRO: Color = Color::from_rgb8(0xC2, 0x56, 0x56);

// Tema global neutro para toda la aplicación
pub fn tema_escritorio() -> Theme {
    Theme::custom(
        "Blaze Graphite".to_string(),
        Palette {
            background: FONDO_SEPARADOR,
            text: TEXTO_PRIMARIO,
            primary: ACENTO_SELECCION,
            success: Color::from_rgb8(0x58, 0x9C, 0x72),
            warning: Color::from_rgb8(0xC4, 0x9A, 0x45),
            danger: ACENTO_PELIGRO,
        },
    )
}

// Fondo oscuro de 1 px que actúa como costura estructural entre paneles acoplados
pub fn contenedor_raiz(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(FONDO_SEPARADOR)),
        text_color: Some(TEXTO_PRIMARIO),
        ..Default::default()
    }
}

// Barra lateral izquierda pegada al borde, plana y compacta como en Photoshop
pub fn contenedor_barra_izquierda(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(SUPERFICIE_BARRA)),
        border: Border {
            color: LINEA_DIVISION,
            width: 0.0,
            radius: 0.0.into(),
        },
        ..Default::default()
    }
}

// Ventana acoplable al ras sin sombras ni bordes inflados
pub fn contenedor_panel(enfocado: bool) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(SUPERFICIE_PANEL)),
        border: Border {
            color: if enfocado { BORDE_ACTIVO } else { LINEA_DIVISION },
            width: if enfocado { 1.0 } else { 0.0 },
            radius: 0.0.into(),
        },
        ..Default::default()
    }
}

// Cabecera compacta y arrastrable de cada ventana acoplable
pub fn cabecera_panel(enfocado: bool) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(if enfocado {
            SUPERFICIE_CABECERA_ACTIVA
        } else {
            SUPERFICIE_CABECERA
        })),
        border: Border {
            color: LINEA_DIVISION,
            width: 0.0,
            radius: 0.0.into(),
        },
        ..Default::default()
    }
}

// Pie de barra de estado o pie de acciones de panel (como el pie de Capas)
pub fn barra_pie(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(SUPERFICIE_CABECERA)),
        ..Default::default()
    }
}

// Fila individual dentro de la lista de capas
pub fn fila_capa(activa: bool) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(if activa {
            SUPERFICIE_ACTIVA
        } else {
            SUPERFICIE_PANEL
        })),
        border: Border {
            color: if activa { BORDE_ACTIVO } else { LINEA_DIVISION },
            width: 1.0,
            radius: 2.0.into(),
        },
        ..Default::default()
    }
}

// Tooltip compacto de escritorio
pub fn contenedor_tooltip(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgb8(0x18, 0x18, 0x1B))),
        text_color: Some(TEXTO_PRIMARIO),
        border: Border {
            color: BORDE_SUTIL,
            width: 1.0,
            radius: 3.0.into(),
        },
        ..Default::default()
    }
}

// Botón de herramienta en la barra izquierda (estado presionado plano y sobrio)
pub fn boton_herramienta(activo: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let fondo = if activo {
            SUPERFICIE_ACTIVA
        } else {
            match status {
                button::Status::Hovered => SUPERFICIE_CONTROL,
                button::Status::Pressed => SUPERFICIE_ACTIVA,
                _ => Color::TRANSPARENT,
            }
        };

        let borde = if activo {
            BORDE_ACTIVO
        } else if matches!(status, button::Status::Hovered) {
            BORDE_SUTIL
        } else {
            Color::TRANSPARENT
        };

        button::Style {
            background: Some(Background::Color(fondo)),
            text_color: if activo { TEXTO_PRIMARIO } else { TEXTO_SECUNDARIO },
            border: Border {
                color: borde,
                width: 1.0,
                radius: 3.0.into(),
            },
            ..Default::default()
        }
    }
}

// Botón compacto de icono sin borde en reposo (cabeceras, barra inferior de capas)
pub fn boton_icono(deshabilitado: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let fondo = if deshabilitado {
            Color::TRANSPARENT
        } else {
            match status {
                button::Status::Hovered => SUPERFICIE_CONTROL_HOVER,
                button::Status::Pressed => SUPERFICIE_ACTIVA,
                _ => Color::TRANSPARENT,
            }
        };

        button::Style {
            background: Some(Background::Color(fondo)),
            text_color: if deshabilitado {
                TEXTO_TENUE
            } else {
                TEXTO_SECUNDARIO
            },
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 3.0.into(),
            },
            ..Default::default()
        }
    }
}

// Pestaña plana para alternar modos (Disco / RGB / Paleta o Papel / Oscuro)
pub fn boton_pestana(activo: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let fondo = if activo {
            SUPERFICIE_ACTIVA
        } else if matches!(status, button::Status::Hovered) {
            SUPERFICIE_CONTROL_HOVER
        } else {
            SUPERFICIE_CONTROL
        };

        button::Style {
            background: Some(Background::Color(fondo)),
            text_color: if activo { TEXTO_PRIMARIO } else { TEXTO_SECUNDARIO },
            border: Border {
                color: if activo { BORDE_ACTIVO } else { BORDE_SUTIL },
                width: 1.0,
                radius: 3.0.into(),
            },
            ..Default::default()
        }
    }
}

// Botón estándar de acción de escritorio (sin brillos ni rellenos chillones)
pub fn boton_plano(peligro: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (fondo, borde, texto) = match (peligro, status) {
            (_, button::Status::Disabled) => (SUPERFICIE_ENTRADA, LINEA_DIVISION, TEXTO_TENUE),
            (true, button::Status::Hovered) => (
                Color::from_rgb8(0x47, 0x26, 0x26),
                ACENTO_PELIGRO,
                TEXTO_PRIMARIO,
            ),
            (true, _) => (SUPERFICIE_CONTROL, BORDE_SUTIL, Color::from_rgb8(0xD8, 0x86, 0x86)),
            (false, button::Status::Hovered) => (SUPERFICIE_CONTROL_HOVER, BORDE_ACTIVO, TEXTO_PRIMARIO),
            (false, button::Status::Pressed) => (SUPERFICIE_ACTIVA, BORDE_ACTIVO, TEXTO_PRIMARIO),
            (false, _) => (SUPERFICIE_CONTROL, BORDE_SUTIL, TEXTO_PRIMARIO),
        };

        button::Style {
            background: Some(Background::Color(fondo)),
            text_color: texto,
            border: Border {
                color: borde,
                width: 1.0,
                radius: 3.0.into(),
            },
            ..Default::default()
        }
    }
}

// Botón transparente que envuelve el nombre de una capa para seleccionarla
pub fn boton_fila_transparente(_theme: &Theme, _status: button::Status) -> button::Style {
    button::Style {
        background: None,
        text_color: TEXTO_PRIMARIO,
        border: Border::default(),
        ..Default::default()
    }
}

// Cuadrado nítido para muestras de paleta y colores recientes
pub fn boton_muestra_color(color: Color, seleccionado: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let borde = if seleccionado {
            Color::WHITE
        } else if matches!(status, button::Status::Hovered) {
            TEXTO_SECUNDARIO
        } else {
            Color::from_rgba8(0x00, 0x00, 0x00, 0.35)
        };

        button::Style {
            background: Some(Background::Color(color)),
            border: Border {
                color: borde,
                width: if seleccionado { 2.0 } else { 1.0 },
                radius: 2.0.into(),
            },
            ..Default::default()
        }
    }
}

// Deslizador compacto y sobrio con tirador rectangular clásico de herramienta gráfica
pub fn deslizador_plano(color_activo: Color) -> impl Fn(&Theme, slider::Status) -> slider::Style {
    move |_theme, status| {
        let color_tirador = match status {
            slider::Status::Hovered | slider::Status::Dragged => TEXTO_PRIMARIO,
            slider::Status::Active => Color::from_rgb8(0xC8, 0xCA, 0xD0),
        };

        slider::Style {
            rail: slider::Rail {
                backgrounds: (
                    Background::Color(color_activo),
                    Background::Color(SUPERFICIE_ENTRADA),
                ),
                width: 4.0,
                border: Border {
                    color: BORDE_SUTIL,
                    width: 1.0,
                    radius: 2.0.into(),
                },
            },
            handle: slider::Handle {
                shape: slider::HandleShape::Rectangle {
                    width: 8,
                    border_radius: 2.0.into(),
                },
                background: Background::Color(color_tirador),
                border_width: 1.0,
                border_color: FONDO_SEPARADOR,
            },
        }
    }
}

// Campo de texto compacto para RGB, HEX y nombre de capa
pub fn entrada_compacta(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let borde = match status {
        text_input::Status::Focused { .. } => ACENTO_SELECCION,
        text_input::Status::Hovered => BORDE_ACTIVO,
        _ => BORDE_SUTIL,
    };

    text_input::Style {
        background: Background::Color(SUPERFICIE_ENTRADA),
        border: Border {
            color: borde,
            width: 1.0,
            radius: 3.0.into(),
        },
        icon: TEXTO_SECUNDARIO,
        placeholder: TEXTO_TENUE,
        value: TEXTO_PRIMARIO,
        selection: Color {
            a: 0.35,
            ..ACENTO_SELECCION
        },
    }
}

// Divisor fino de 1 px entre secciones dentro de un panel
pub fn separador(_theme: &Theme) -> rule::Style {
    rule::Style {
        color: BORDE_SUTIL,
        radius: 0.0.into(),
        fill_mode: rule::FillMode::Full,
        snap: true,
    }
}

// Estilo del gestor de acople PaneGrid (guía sobria al arrastrar o redimensionar ventanas)
pub fn cuadricula_paneles(_theme: &Theme) -> pane_grid::Style {
    pane_grid::Style {
        hovered_region: pane_grid::Highlight {
            background: Background::Color(Color {
                a: 0.18,
                ..ACENTO_SELECCION
            }),
            border: Border {
                width: 1.5,
                color: ACENTO_SELECCION,
                radius: 0.0.into(),
            },
        },
        hovered_split: pane_grid::Line {
            color: ACENTO_SELECCION,
            width: 2.0,
        },
        picked_split: pane_grid::Line {
            color: TEXTO_PRIMARIO,
            width: 2.0,
        },
    }
}
