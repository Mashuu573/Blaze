use std::fs::read_dir;
use iced::{mouse, theme};
use iced::widget::{canvas};
use iced::{Color, Rectangle, Renderer, Theme, Element};

#[derive(Debug)]
struct Circle{
    radius: f32,
}

impl<Message> canvas::Program<Message> for Circle {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor
    ) -> Vec<canvas::Geometry>{
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let circle = canvas::Path::circle(frame.center(), self.radius);
        frame.fill(&circle, Color::BLACK);
        vec![frame.into_geometry()]
    }

}



type Message = ();

#[derive(Default)]
struct MyApp {}

impl MyApp{
    fn update(&mut self, _message: Message) {}

    fn view(&self) -> Element<'_, Message> {
        canvas(Circle { radius: 50.0 }).into()
    }

}

pub fn gui() -> iced::Result {
    iced::application(MyApp::default, MyApp::update, MyApp::view)
        .title("My App")
        .run()
}