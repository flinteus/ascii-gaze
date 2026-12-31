use x11rb::connection::Connection;
use x11rb::protocol::xproto::ConnectionExt;
use x11rb::protocol::xproto::Window;
use x11rb::rust_connection::RustConnection;

use terminal_size::{Height, Width, terminal_size};

use crate::config::{HEIGHT, WIDTH};

pub struct MouseTracker {
    connection: RustConnection,
    root: u32,
    window: Window,
}

impl MouseTracker {
    /// craetes a new mouse tracker and connect to the x server
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let (connection, screen_num) = RustConnection::connect(None)?;

        let screen = &connection.setup().roots[screen_num];

        let root: u32 = screen.root;
        let window: u32 = connection.get_input_focus()?.reply()?.focus;

        Ok(Self {
            connection,
            root,
            window,
        })
    }

    /// returns the current cursor position in pixels
    pub fn position(&self) -> Result<(i16, i16), Box<dyn std::error::Error>> {
        let reply = self.connection.query_pointer(self.root)?.reply()?;

        Ok((reply.root_x, reply.root_y))
    }

    /// returns the normalized cursor position
    pub fn normalized_position(&self) -> Result<(f32, f32), Box<dyn std::error::Error>> {
        let (root_x, root_y) = self.position()?;
        let (_, _, width, height) = self.window_geometry()?;

        let (center_x, center_y) = self.eye_center()?;

        let dx: f32 = root_x as f32 - center_x;
        let dy: f32 = root_y as f32 - center_y;

        let normalised_x = (dx / (width as f32 / 2.0)).clamp(-1.0, 1.0);
        let normalised_y = (dy / (height as f32 / 2.0)).clamp(-1.0, 1.0);

        Ok((normalised_x, normalised_y))
    }

    /// returns terminal window geometry
    pub fn window_geometry(&self) -> Result<(i16, i16, u16, u16), Box<dyn std::error::Error>> {
        let geometry = self.connection.get_geometry(self.window)?.reply()?;

        let position = self
            .connection
            .translate_coordinates(self.window, self.root, 0, 0)?
            .reply()?;

        Ok((
            position.dst_x,
            position.dst_y,
            geometry.width,
            geometry.height,
        ))
    }

    /// returns the approximate terminal cell size in pizels
    fn cell_size(&self) -> Result<(f32, f32), Box<dyn std::error::Error>> {
        let (_, _, width, height) = self.window_geometry()?;
        let (Width(columns), Height(rows)) =
            terminal_size().ok_or("Failed to get terminal size")?;

        if columns == 0 || rows == 0 {
            return Err("Invalid terminal size".into());
        }

        let cell_width = width as f32 / columns as f32;
        let cell_height = height as f32 / rows as f32;

        Ok((cell_width, cell_height))
    }

    /// retruns the eye center in screen coordinates
    fn eye_center(&self) -> Result<(f32, f32), Box<dyn std::error::Error>> {
        let (window_x, window_y, _, _) = self.window_geometry()?;
        let (cell_width, cell_height) = self.cell_size()?;

        let center_x = window_x as f32 + ((WIDTH as f32 * cell_width) / 2.0);
        let center_y = window_y as f32 + ((HEIGHT as f32 * cell_height) / 2.0);

        Ok((center_x, center_y))
    }
}
