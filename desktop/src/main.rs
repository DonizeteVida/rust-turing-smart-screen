use anyhow::{Context, Result};
use image::{EncodableLayout, ImageReader};

const DISPLAY_WIDTH: u16 = 320;
const DISPLAY_HEIGHT: u16 = 480;

fn rgb888_to_rgb565(buf: &[u8; 3]) -> [u8; 2] {
    let r = buf[0] as u16;
    let g = buf[1] as u16;
    let b = buf[2] as u16;

    //it will convert
    //RGB888 - 24 bits to
    //RGB565 - 16 bits
    let word = ((r & 0b11111000) << 8) | ((g & 0b11111100) << 3) | (b >> 3);
    [word as u8, (word >> 8) as u8]
}

fn display_draw_image(
    display: &mut turingsmartscreen::Display<Box<dyn serialport::SerialPort>>,
    path: &str,
) -> Result<()> {
    display.send_draw_rect(0, 0, display.width - 1, display.height - 1)?;

    let bytes = ImageReader::open(path)?
        .decode()?
        .into_rgb8()
        .as_bytes()
        .as_chunks::<3>()
        .0
        .into_iter()
        .flat_map(rgb888_to_rgb565)
        .collect::<Vec<_>>();

    assert!(bytes.len() == (display.width as usize * display.height as usize * 2));

    display.send(bytes.as_ref())
}

fn main() -> Result<()> {
    let serial_port_infos = serialport::available_ports()?;
    println!("Available ports: {:#?}", serial_port_infos);

    let usb_35_inchip_port = serial_port_infos
        .into_iter()
        .find(|serial_port_info| {
            if let serialport::SerialPortType::UsbPort(ref usb) = serial_port_info.port_type {
                usb.serial_number.as_deref() == Some("USB35INCHIPSV2")
            } else {
                false
            }
        })
        .context("USB35INCHIPSV2 not found")?;

    let serial_port = serialport::new(usb_35_inchip_port.port_name, 115_200).open()?;

    let mut display = turingsmartscreen::Display::new(serial_port, DISPLAY_WIDTH, DISPLAY_HEIGHT)?;
    println!("{:#?}", display);

    display_draw_image(&mut display, "docs/sample.jpg")
}
