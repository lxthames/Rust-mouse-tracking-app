use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

// Entry point: This runs when the Wasm module loads
#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    // 1. Setup Debugging
    console_error_panic_hook::set_once();

    // 2. DOM Initialization
    let window = web_sys::window().expect("no global `window` exists");
    let document = window.document().expect("should have a document on window");
    let body = document.body().expect("document should have a body");

    // 3. Create Canvas dynamically
    let canvas = document
        .create_element("canvas")?
        .dyn_into::<web_sys::HtmlCanvasElement>()?;
    
    canvas.set_width(800);
    canvas.set_height(600);
    canvas.set_attribute("style", "border: 2px solid #333; cursor: crosshair; background-color: #fff;")?;
    
    // Add canvas to DOM
    body.append_child(&canvas)?;

    // 4. Get 2D Rendering Context
    let context = canvas
        .get_context("2d")?
        .unwrap()
        .dyn_into::<web_sys::CanvasRenderingContext2d>()?;

    context.set_stroke_style(&JsValue::from_str("black"));
    context.set_line_width(4.0);
    context.set_line_cap("round");

    // 5. State Management
    // We use Rc<RefCell> to share the 'pressed' state and 'context' between closures
    let pressed = Rc::new(RefCell::new(false));
    let context = Rc::new(context);

    {
        // --- Mouse Down Event ---
        let pressed = pressed.clone();
        let context = context.clone();
        
        let closure = Closure::<dyn FnMut(_)>::new(move |event: web_sys::MouseEvent| {
            *pressed.borrow_mut() = true;
            context.begin_path();
            context.move_to(event.offset_x() as f64, event.offset_y() as f64);
        });
        
        canvas.add_event_listener_with_callback("mousedown", closure.as_ref().unchecked_ref())?;
        closure.forget(); // Leak memory intentionally so JS keeps the listener alive
    }

    {
        // --- Mouse Move Event ---
        let pressed = pressed.clone();
        let context = context.clone();
        
        let closure = Closure::<dyn FnMut(_)>::new(move |event: web_sys::MouseEvent| {
            if *pressed.borrow() {
                context.line_to(event.offset_x() as f64, event.offset_y() as f64);
                context.stroke();
            }
        });
        
        canvas.add_event_listener_with_callback("mousemove", closure.as_ref().unchecked_ref())?;
        closure.forget();
    }

    {
        // --- Mouse Up Event ---
        let pressed = pressed.clone();
        let context = context.clone();
        
        let closure = Closure::<dyn FnMut(_)>::new(move |event: web_sys::MouseEvent| {
            *pressed.borrow_mut() = false;
            context.line_to(event.offset_x() as f64, event.offset_y() as f64);
            context.stroke();
        });
        
        canvas.add_event_listener_with_callback("mouseup", closure.as_ref().unchecked_ref())?;
        closure.forget();
    }

    Ok(())
}