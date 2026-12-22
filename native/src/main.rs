use std::num::NonZeroU32;
use std::sync::Arc;

use softbuffer::{Context, Surface};
use winit::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::Window,
};

fn rounded_rect(buffer: &mut [u32], width: usize, height: usize, x: i32, y: i32, w: i32, h: i32, radius: i32, color: u32) {
    let r = radius.max(0);
    for py in y.max(0)..(y + h).min(height as i32) {
        for px in x.max(0)..(x + w).min(width as i32) {
            let dx = if px < x + r { x + r - px } else if px >= x + w - r { px - (x + w - r - 1) } else { 0 };
            let dy = if py < y + r { y + r - py } else if py >= y + h - r { py - (y + h - r - 1) } else { 0 };
            if dx * dx + dy * dy <= r * r || dx == 0 || dy == 0 {
                buffer[py as usize * width + px as usize] = color;
            }
        }
    }
}

fn draw(buffer: &mut [u32], width: usize, height: usize) {
    for y in 0..height {
        for x in 0..width {
            let glow_a = ((x as f32 / width.max(1) as f32) * 36.0) as u32;
            let glow_b = ((y as f32 / height.max(1) as f32) * 28.0) as u32;
            buffer[y * width + x] = 0xff081126 | (glow_a << 16) | (glow_b << 8);
        }
    }
    rounded_rect(buffer, width, height, 18, 18, width as i32 - 36, 52, 16, 0xd92a3856);
    rounded_rect(buffer, width, height, 38, 112, (width as i32 / 2) - 58, 230, 24, 0xd9293654);
    rounded_rect(buffer, width, height, width as i32 / 2 + 10, 112, (width as i32 / 2) - 48, 118, 22, 0xd9263450);
    rounded_rect(buffer, width, height, width as i32 / 2 + 10, 246, (width as i32 / 2) - 48, 96, 22, 0xd9263450);
    let dock_w = 360;
    rounded_rect(buffer, width, height, (width as i32 - dock_w) / 2, height as i32 - 82, dock_w, 58, 20, 0xe62a3856);
    for index in 0..5 {
        let x = (width as i32 - dock_w) / 2 + 16 + index * 64;
        rounded_rect(buffer, width, height, x, height as i32 - 70, 42, 34, 11, if index == 0 { 0xff9cd6ff } else { 0xe64b5d7d });
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoop::new()?;
    let window = Arc::new(event_loop.create_window(Window::default_attributes().with_title("Orivelle Shell").with_decorations(false))?);
    let context = Context::new(window.clone())?;
    let mut surface = Surface::new(&context, window.clone())?;
    event_loop.run(move |event, event_loop| {
        event_loop.set_control_flow(ControlFlow::Wait);
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => event_loop.exit(),
            Event::WindowEvent { event: WindowEvent::Resized(size), .. } => {
                let width = NonZeroU32::new(size.width.max(1)).unwrap();
                let height = NonZeroU32::new(size.height.max(1)).unwrap();
                let _ = surface.resize(width, height);
                window.request_redraw();
            }
            Event::AboutToWait => window.request_redraw(),
            Event::WindowEvent { event: WindowEvent::RedrawRequested, .. } => {
                let size = window.inner_size();
                if let Ok(mut buffer) = surface.buffer_mut() {
                    draw(&mut buffer, size.width as usize, size.height as usize);
                    let _ = buffer.present();
                }
            }
            _ => {}
        }
    })?;
    Ok(())
}
