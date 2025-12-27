mod window;
use window::Window;

fn main() {
    let window = Window::new("Graphcs from scratch", 512, 512);

    while !window.should_close() {}
}
