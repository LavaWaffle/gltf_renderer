mod window;
use window::Window;

fn main() {
    let mut window = Window::new("Graphcs from scratch", 512, 512);

    while !window.should_close() {
        window.update();
    }
}
