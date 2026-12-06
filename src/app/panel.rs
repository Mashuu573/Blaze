use iced::widget::pane_grid::{self, Axis, Configuration};

use crate::ui::iconos::TipoIcono;

// Dockable panel types available in Blaze's workspace
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoPanel {
    Lienzo,
    Foto,
    Propiedades,
    Capas,
    Espacio,
}

impl TipoPanel {
    // English window title shown in each draggable title bar
    pub fn titulo(self) -> &'static str {
        match self {
            TipoPanel::Lienzo => "Canvas",
            TipoPanel::Foto => "Photo",
            TipoPanel::Propiedades => "Color & Brush",
            TipoPanel::Capas => "Layers",
            TipoPanel::Espacio => "Studio",
        }
    }

    pub fn icono(self) -> TipoIcono {
        match self {
            TipoPanel::Lienzo => TipoIcono::Pincel,
            TipoPanel::Foto => TipoIcono::Foto,
            TipoPanel::Propiedades => TipoIcono::Propiedades,
            TipoPanel::Capas => TipoIcono::Capas,
            TipoPanel::Espacio => TipoIcono::Estudio,
        }
    }

    pub fn siguiente_al_dividir(self) -> Self {
        match self {
            TipoPanel::Lienzo => TipoPanel::Foto,
            TipoPanel::Foto => TipoPanel::Propiedades,
            TipoPanel::Propiedades => TipoPanel::Capas,
            TipoPanel::Capas => TipoPanel::Lienzo,
            TipoPanel::Espacio => TipoPanel::Lienzo,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PanelVentana {
    pub tipo: TipoPanel,
}

impl PanelVentana {
    pub fn new(tipo: TipoPanel) -> Self {
        Self { tipo }
    }
}

// Default docked layout: Photo + Canvas on the left/center, Color & Brush + Layers on the right (Studio disabled)
pub fn distribucion_inicial() -> pane_grid::State<PanelVentana> {
    let configuracion = Configuration::Split {
        axis: Axis::Vertical,
        ratio: 0.77,
        a: Box::new(Configuration::Split {
            axis: Axis::Vertical,
            ratio: 0.25,
            a: Box::new(Configuration::Pane(PanelVentana::new(TipoPanel::Foto))),
            b: Box::new(Configuration::Pane(PanelVentana::new(TipoPanel::Lienzo))),
        }),
        b: Box::new(Configuration::Split {
            axis: Axis::Horizontal,
            ratio: 0.58,
            a: Box::new(Configuration::Pane(PanelVentana::new(
                TipoPanel::Propiedades,
            ))),
            b: Box::new(Configuration::Pane(PanelVentana::new(TipoPanel::Capas))),
        }),
    };

    pane_grid::State::with_configuration(configuracion)
}
