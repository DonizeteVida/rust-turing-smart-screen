use std::time::Duration;

use jni::objects::{JClass, JString};
use jni::{EnvUnowned, jni_str};

use nusb::MaybeFuture;
use nusb::descriptors::TransferType;
use nusb::transfer::{Bulk, Direction, Out};

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_turing_smart_screen_TuringSmartScreen_helloWorld<'local>(
    mut unowned_env: EnvUnowned<'local>,
    _: JClass<'local>,
) -> JString<'local> {
    unowned_env
        .with_env(|env| -> jni::errors::Result<_> { JString::from_str(env, "Hello from Rust") })
        .resolve::<jni::errors::ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_turing_smart_screen_TuringSmartScreen_init<'local>(
    mut unowned_env: EnvUnowned<'local>,
    _: JClass<'local>,
) {
    unowned_env
        .with_env(|_| -> jni::errors::Result<_> {
            android_logger::init_once(
                android_logger::Config::default().with_max_level(log::LevelFilter::Trace),
            );

            log::info!("Native logger initialized");

            Ok(())
        })
        .resolve::<jni::errors::ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_turing_smart_screen_TuringSmartScreen_debug<'local>(
    mut unowned_env: EnvUnowned<'local>,
    _: JClass<'local>,
    raw_fd: i32,
) {
    log::debug!("raw_fd {raw_fd}");

    unowned_env
        .with_env(|env| -> jni::errors::Result<()> {
            use std::os::fd::BorrowedFd;

            let owned_fd = unsafe { BorrowedFd::borrow_raw(raw_fd).try_clone_to_owned() };

            let owned_fd = match owned_fd {
                Ok(fd) => fd,
                Err(e) => {
                    env.throw_new(jni_str!("java/lang/RuntimeException"), jni_str!("FD ERROR"))?;
                    return Ok(());
                }
            };

            let device = match nusb::Device::from_fd(owned_fd).wait() {
                Ok(device) => device,
                Err(e) => {
                    env.throw_new(jni_str!("java/lang/RuntimeException"), jni_str!("DEVICE"))?;
                    return Ok(());
                }
            };

            // Interface: 0
            // Alternate setting: 0
            // Endpoint: 0x81, Type: Interrupt, Direction: In, Max packet size: 8
            // Interface: 1
            // Alternate setting: 0
            // Endpoint: 0x82, Type: Bulk, Direction: In, Max packet size: 64
            // Endpoint: 0x03, Type: Bulk, Direction: Out, Max packet size: 64

            let mut selected_interface: u8 = 0; // 0x01 is expected for TuringSmartScreen
            let mut selected_endpoint:  u8 = 0; // 0x03 is expected for TuringSmartScreen

            for config in device.configurations() {
                log::debug!("Configuration: {}", config.configuration_value());

                for interface in config.interfaces() {
                    log::debug!("Interface: {}", interface.interface_number());

                    for alt in interface.alt_settings() {
                        log::debug!("Alternate setting: {}", alt.alternate_setting());

                        for endpoint in alt.endpoints() {
                            log::debug!("Endpoint: 0x{:02x}, Type: {:?}, Direction: {:?}, Max packet size: {}",
                                endpoint.address(),
                                endpoint.transfer_type(),
                                endpoint.direction(),
                                endpoint.max_packet_size()
                            );

                            if endpoint.transfer_type() == TransferType::Bulk && endpoint.direction() == Direction::Out {
                                selected_interface = interface.interface_number();
                                selected_endpoint = endpoint.address();
                            }
                        }
                    }
                }
            }

            const DISPLAY_WIDTH: u16 = 320;
            const DISPLAY_HEIGHT: u16 = 480;

            let interface = device.claim_interface(selected_interface).wait().unwrap();
            let mut endpoint = interface.endpoint::<Bulk, Out>(selected_endpoint).unwrap();

            // Define full-screen rectangle.
            let x = 0u16;
            let y = 0u16;
            let end_x = DISPLAY_WIDTH - 1;
            let end_y = DISPLAY_HEIGHT - 1;

            let mut command = [0u8; 6];

            command[0] = (x >> 2) as u8;
            command[1] = ((x << 6) | (y >> 4)) as u8;
            command[2] = ((y << 4) | (end_x >> 6)) as u8;
            command[3] = ((end_x << 2) | (end_y >> 8)) as u8;
            command[4] = end_y as u8;
            command[5] = 197;

            // Send rectangle command.
            let completion = endpoint.transfer_blocking(
                command.to_vec().into(),
                Duration::from_secs(60),
            );

            completion.status.unwrap();

            let mut pixels = Vec::with_capacity(
                DISPLAY_WIDTH as usize * DISPLAY_HEIGHT as usize * 2
            );

            let color = rand::random::<u16>();

            for _ in 0..(DISPLAY_WIDTH as usize * DISPLAY_HEIGHT as usize) {
                pixels.extend_from_slice(&color.to_be_bytes());
            }

            log::debug!("Sending {} bytes of white pixels", pixels.len());

            // Send bitmap.
            let completion = endpoint.transfer_blocking(
                pixels.into(),
                Duration::from_secs(60),
            );

            match completion.status {
                Ok(()) => log::debug!("Full screen painted white successfully"),
                Err(e) => log::error!("USB transfer failed: {:?}", e),
            }

            Ok(())
        })
        .resolve::<jni::errors::ThrowRuntimeExAndDefault>();
}
