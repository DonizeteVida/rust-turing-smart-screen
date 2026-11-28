use anyhow::Result;

enum DisplayCommand {
    Clear = 102,
    ScreenOff = 108,
    ScreenOn = 109,
    DisplayBitmap = 197,
}

#[derive(Debug)]
pub struct Display<W: std::io::Write> {
    pub width: u16,
    pub height: u16,
    writer: W,
}

impl<W: std::io::Write> Display<W> {
    pub fn new(writer: W, width: u16, height: u16) -> Result<Self> {
        Ok(Self {
            width,
            height,
            writer,
        })
    }

    pub fn send(&mut self, bytes: &[u8]) -> Result<()> {
        if cfg!(debug_assertions) && false {
            println!("{:?}", bytes.to_ascii_lowercase());
        }

        Ok(self.writer.write_all(bytes)?)
    }

    fn send_statefull_command(
        &mut self,
        display_command: DisplayCommand,
        x: u16,
        y: u16,
        _x: u16,
        _y: u16,
    ) -> Result<()> {
        let mut buffer = [0u8; 6];

        //  X 10 bits, 8 MSB written, 2 remaining
        buffer[0] = (x >> 2) as u8;

        //  X 10 bits, 2 LSB written, 0 remaining
        //  Y 10 bits, 6 MSB written, 4 remaining
        buffer[1] = (x << 6) as u8 + (y >> 4) as u8;

        //  Y 10 bits, 4 LSB written, 0 remaining
        // _X 10 bits, 4 MSB written, 6 remaining
        buffer[2] = (y << 4) as u8 + (_x >> 6) as u8;

        // _X 10 bits, 6 LSB written, 0 remaining
        // _Y 10 bits, 2 MSB written, 8 remaining
        buffer[3] = (_x << 2) as u8 + (_y >> 8) as u8;

        // _Y 10 bits, 8 LSB written, 0 remaining
        buffer[4] = _y as u8;

        buffer[5] = display_command as u8;

        self.send(&buffer)
    }

    fn send_stateless_command(&mut self, display_command: DisplayCommand) -> Result<()> {
        let mut buf = [0u8; 6];
        buf[5] = display_command as u8;
        self.send(&buf)
    }

    fn clear(&mut self) -> Result<()> {
        self.send_stateless_command(DisplayCommand::Clear)
    }

    fn turn_on(&mut self) -> Result<()> {
        self.send_stateless_command(DisplayCommand::ScreenOn)
    }

    fn turn_off(&mut self) -> Result<()> {
        self.send_stateless_command(DisplayCommand::ScreenOff)
    }

    pub fn send_draw_rect(
        &mut self,
        start_x: u16,
        start_y: u16,
        end_x: u16,
        end_y: u16,
    ) -> Result<()> {
        self.send_statefull_command(
            DisplayCommand::DisplayBitmap,
            start_x,
            start_y,
            end_x,
            end_y,
        )
    }
}
