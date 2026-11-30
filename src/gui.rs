use std::fs::read_dir;
use iced::{mouse, theme, Point};
use iced::widget::{canvas};
use iced::{Color, Rectangle, Renderer, Theme, Element};
use iced::widget::canvas::Fill;

#[derive(Debug)]
struct Circle{
    radius: f32,
}

impl<Message> canvas::Program<Message> for Circle{
        type State = bool;
        fn update(
            &self,
            draw: &mut bool,
            event: &canvas::Event,
            bounds: Rectangle,
            cursor: mouse::Cursor,
        ) -> Option<canvas::Action<Message>> {
            let posicion = cursor.position_in(bounds)?;

            match event {
                canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                    *draw = true;
                    Some(canvas::Action::request_redraw())
                }
                canvas::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                    *draw = false;
                    Some(canvas::Action::request_redraw())
                }
                canvas::Event::Mouse(mouse::Event::CursorMoved {position}) => {
                    Some(canvas::Action::request_redraw())
                }
                _ => None,
            }
        }
        fn draw(
            &self,
            _state: &bool,
            renderer: &Renderer,
            _theme: &Theme,
            bounds: Rectangle,
            cursor: mouse::Cursor
        ) -> Vec<canvas::Geometry>{
            let mut frame = canvas::Frame::new(renderer, bounds.size());
            let center = cursor.position_in(bounds).unwrap_or(frame.center());
            let circle = canvas::Path::circle(center, self.radius);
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

        canvas(Circle { radius: 50.0 })
        .width(iced::Fill).height(iced::Fill)
        .into()
    }

}

pub fn gui() -> iced::Result {
    iced::application(MyApp::default, MyApp::update, MyApp::view)
        .title("My App")
        .run()
}