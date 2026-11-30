use std::fs::read_dir;
use iced::{mouse, theme, Point};
use iced::widget::{canvas};
use iced::{Color, Rectangle, Renderer, Theme, Element};
use iced::border::radius;
use iced::widget::canvas::Fill;

#[derive(Debug)]
// defino el radio del circulo
struct Circle{
    radius: f32,
}
#[derive(Default)]
// Manejo el estado de dibujado y las coordenadas donde se ubica el mouse
struct CanvasState {
    draw: bool,
    points: Vec<Vec<Point>>
}
impl<Message> canvas::Program<Message> for Circle{
    type State = CanvasState;

        fn update(
            &self,
            state: &mut Self::State,
            event: &canvas::Event,
            bounds: Rectangle,
            cursor: mouse::Cursor,
        ) -> Option<canvas::Action<Message>> {
            let posicion = cursor.position_in(bounds)?;

            match event {
                canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                    state.draw = true;
                    state.points.push(vec![posicion]);
                    Some(canvas::Action::request_redraw())
                }
                canvas::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                    state.draw = false;
                    Some(canvas::Action::request_redraw())
                }
                canvas::Event::Mouse(mouse::Event::CursorMoved {position}) => {
                    if state.draw{
                        if let Some(trazo) = state.points.last_mut(){
                            trazo.push(posicion);
                        }
                    }
                    Some(canvas::Action::request_redraw())
                }
                _ => None,
            }
        }
        fn draw(
            &self,
            state: &CanvasState,
            renderer: &Renderer,
            _theme: &Theme,
            bounds: Rectangle,
            cursor: mouse::Cursor
        ) -> Vec<canvas::Geometry>{
            let mut frame = canvas::Frame::new(renderer, bounds.size());
            if let Some(center) = cursor.position_in(bounds){
                let circle = canvas::Path::circle(center, self.radius);
                frame.stroke(&circle, canvas::Stroke::default());
            }
            for trazo in &state.points{
                if let Some((first, rest)) = trazo.split_first(){
                    let path = canvas::Path::new(|builder| {
                        builder.move_to(*first);
                        for point in rest{
                            builder.line_to(*point);
                        }
                    });
                    frame.stroke(&path, canvas::Stroke::default());
                }
            }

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