use embedded_graphics_core::pixelcolor::Rgb565;
use embedded_hal_async::delay::DelayNs;

use crate::{
    dcs::{
        BitsPerPixel, ExitSleepMode, InterfaceExt, PixelFormat, SetAddressMode, SetDisplayOn,
        SetInvertMode, SetPixelFormat,
    },
    interface::{Interface, InterfaceKind},
    models::{Model, ModelInitError},
    options::ModelOptions,
    ConfigurationError,
};

/// GC9B72 display in Rgb565 color mode.
pub struct GC9B72;

impl Model for GC9B72 {
    type ColorFormat = Rgb565;
    const FRAMEBUFFER_SIZE: (u16, u16) = (360, 360);

    async fn init<DELAY, DI>(
        &mut self,
        di: &mut DI,
        delay: &mut DELAY,
        options: &ModelOptions,
    ) -> Result<SetAddressMode, ModelInitError<DI::Error>>
    where
        DELAY: DelayNs,
        DI: Interface,
    {
        if !matches!(
            DI::KIND,
            InterfaceKind::Serial4Line | InterfaceKind::Parallel8Bit | InterfaceKind::Parallel16Bit
        ) {
            return Err(ModelInitError::InvalidConfiguration(
                ConfigurationError::UnsupportedInterface,
            ));
        }

        let madctl = SetAddressMode::from(options);

        delay.delay_us(120_000).await;

        di.write_raw(0xFE, &[]).await?;
        di.write_raw(0xEF, &[]).await?;
        di.write_raw(0x80, &[0x19]).await?;
        di.write_raw(0x82, &[0x09]).await?;
        di.write_raw(0x83, &[0x03]).await?;
        di.write_raw(0x88, &[0x00]).await?;
        di.write_raw(0x89, &[0x38]).await?;
        di.write_raw(0x8A, &[0x40]).await?;
        di.write_raw(0x8B, &[0x0A]).await?;
        di.write_raw(0x8C, &[0x00]).await?;
        di.write_raw(0x81, &[0xFF]).await?;
        di.write_raw(0x84, &[0xFF]).await?;
        di.write_raw(0x85, &[0xFF]).await?;
        di.write_raw(0x86, &[0xFF]).await?;
        di.write_raw(0x87, &[0xFF]).await?;
        di.write_raw(0x8E, &[0xFF]).await?;
        di.write_raw(0x8F, &[0xFF]).await?;
        di.write_raw(0x98, &[0x3E]).await?;
        di.write_raw(0x99, &[0x3E]).await?;
        di.write_raw(0x7D, &[0x72]).await?;

        di.write_raw(
            0x70,
            &[0x02, 0x03, 0x03, 0x06, 0x03, 0x03, 0x09, 0x07, 0x09, 0x03],
        )
        .await?;

        di.write_raw(0x90, &[0x06, 0x06, 0x01, 0x01]).await?;
        di.write_raw(0x93, &[0x02, 0xFF, 0x00]).await?;
        di.write_raw(0xCB, &[0x02]).await?;
        di.write_raw(0xFB, &[0x00, 0x00]).await?;
        di.write_raw(0xF6, &[0xC0]).await?;
        di.write_raw(0x6C, &[0x00, 0x00, 0x22, 0x00, 0xCC, 0x04, 0x58])
            .await?;
        di.write_raw(0xAA, &[0x0B, 0x00]).await?;
        di.write_raw(0xEC, &[0x07]).await?;
        di.write_raw(0xF9, &[0x40]).await?;
        di.write_raw(0xEB, &[0x01, 0x67]).await?;
        di.write_raw(0x74, &[0x01, 0x60, 0x00, 0x00, 0x00, 0x00])
            .await?;
        di.write_raw(0xB5, &[0x14, 0x14, 0x14]).await?;

        di.write_raw(
            0x6E,
            &[
                0x0B, 0x0B, 0x09, 0x09, 0x13, 0x13, 0x11, 0x11, 0x16, 0x15, 0x01, 0x04, 0x00, 0x0D,
                0x1D, 0x00, 0x00, 0x1D, 0x0D, 0x00, 0x04, 0x08, 0x15, 0x16, 0x12, 0x12, 0x14, 0x14,
                0x0A, 0x0A, 0x0C, 0x0C,
            ],
        )
        .await?;

        di.write_raw(0x60, &[0x38, 0x1C, 0x13, 0x56]).await?;
        di.write_raw(0x61, &[0xF8, 0x0A, 0x13, 0x56]).await?;
        di.write_raw(0x62, &[0xF8, 0x0B, 0x13, 0x56]).await?;
        di.write_raw(0x63, &[0x38, 0x1C, 0x13, 0x56]).await?;
        di.write_raw(0x64, &[0x38, 0x20, 0x72, 0xF8, 0x13, 0x56])
            .await?;
        di.write_raw(0x65, &[0x78, 0x1A, 0x70, 0x0B, 0x56, 0x13])
            .await?;
        di.write_raw(0x66, &[0x38, 0x24, 0x72, 0xFC, 0x13, 0x56])
            .await?;
        di.write_raw(0x68, &[0xB3, 0x08, 0x0E, 0x08, 0x0E, 0x0A, 0x0A])
            .await?;
        di.write_raw(0x69, &[0xB3, 0x08, 0x0E, 0x08, 0x0E, 0x0A, 0x0A])
            .await?;
        di.write_raw(0x6A, &[0x00, 0x00]).await?;

        let pf = PixelFormat::with_all(BitsPerPixel::from_rgb_color::<Self::ColorFormat>());
        di.write_command(SetPixelFormat::new(pf)).await?; // COLMOD: 16 bits / pixel (RGB565)
        di.write_command(madctl).await?; // MADCTL

        di.write_raw(0x7C, &[0xB6, 0x29]).await?;
        di.write_raw(0xAC, &[0x40]).await?;
        di.write_raw(0xC3, &[0x1A]).await?;
        di.write_raw(0xC4, &[0x24]).await?;
        di.write_raw(0xC9, &[0x2F]).await?;

        di.write_raw(0xF0, &[0x11, 0x17, 0x08, 0x06, 0x05, 0x38])
            .await?;
        di.write_raw(0xF1, &[0x4D, 0x72, 0x72, 0x2D, 0x34, 0x8F])
            .await?;
        di.write_raw(0xF2, &[0x11, 0x17, 0x08, 0x06, 0x05, 0x38])
            .await?;
        di.write_raw(0xF3, &[0x4D, 0x72, 0x72, 0x2D, 0x34, 0x8F])
            .await?;

        di.write_raw(0xB4, &[0x0A]).await?;
        di.write_raw(0x35, &[0x00]).await?;

        di.write_raw(0xFE, &[]).await?;
        di.write_raw(0xEE, &[]).await?;

        di.write_command(SetInvertMode::new(options.invert_colors))
            .await?; // set color inversion

        di.write_command(ExitSleepMode).await?; // turn off sleep
        delay.delay_us(120_000).await;

        di.write_command(SetDisplayOn).await?; // turn on display
        delay.delay_us(20_000).await;

        Ok(madctl)
    }
}
