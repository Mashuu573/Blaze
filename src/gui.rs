use iced::widget::canvas;
use iced::{ Element, Fill};


// Punto de entrada de la interfaz gráfica
pub fn gui() -> iced::Result {
    iced::application(MyApp::default, MyApp::update, MyApp::view)
        .title("My App")
        .run()
}

// Tipo de mensaje vacío porque la app todavía no procesa eventos globales
type Message = ();

// Estado principal de la aplicación
#[derive(Default)]
struct MyApp {}

impl MyApp {
    fn update(&mut self, _message: Message) {}

    // Construye la vista ocupando toda la ventana con el lienzo
    fn view(&self) -> Element<'_, Message> {
        //canvas()
        iced::widget::container("").width(Fill).height(Fill).into()
        //    .width(Fill)
        //    .height(Fill)
        //    .into()
    }
}

