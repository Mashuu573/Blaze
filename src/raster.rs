use std::os::raw::c_int;
use iced::Point;

struct lienzo{
    ancho : u32,
    alto : u32,
    pixeles: Vec<u8>,
    last_point: Option<Point>,
}