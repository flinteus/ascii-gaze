use x11rb::connection::Connection;
use x11rb::protocol::xproto::ConnectionExt;
use x11rb::rust_connection::RustConnection;

pub struct MouseTracker {
    connection: RustConnection,
    root: u32,
    screen_width: u16,
    screen_height: u16,
}

impl MouseTracker {
    /// craetes a new mouse tracker and connect to the x server
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let (connection, screen_num) = RustConnection::connect(None)?;

        let screen = &connection.setup().roots[screen_num];

        let root: u32 = screen.root;
        let screen_width: u16 = screen.width_in_pixels;
        let screen_height: u16 = screen.height_in_pixels;

        Ok(Self {
            connection,
            root,
            screen_width,
            screen_height,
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

        let normalised_x: f32 =
            ((2.0 * root_x as f32 / (self.screen_width as f32 - 1.0)) - 1.0).clamp(-1.0, 1.0);
        let normalised_y: f32 =
            ((2.0 * root_y as f32 / (self.screen_height as f32 - 1.0)) - 1.0).clamp(-1.0, 1.0);

        Ok((normalised_x, normalised_y))
    }
}
