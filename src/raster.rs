use std::os::raw::c_int;
use iced::Point;
use iced::widget::canvas::path::lyon_path::geom::euclid::num::Ceil;

struct Lienzo{
    ancho : u32,
    alto : u32,
    pixeles: Vec<u8>,
    last_point: Option<Point>,
}

impl Lienzo{
    fn new(ancho : u32, alto : u32) -> Self {
        let total_bytes = (ancho * alto * 4 ) as usize;

        Self{
            ancho,
            alto,
            pixeles: vec![0; total_bytes],
            last_point: None,
        }
    }
}