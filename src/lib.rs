#![doc = include_str!("../README.md")]
#![no_std]

/// CYW43xx SoC WiFi firmware blob
///
/// # Important
/// Please note the licensing information from the [README.md](../README.md#license), as well as the licensing
/// information from <https://github.com/georgerobotics/cyw43-driver/tree/main/firmware>.
#[cfg(feature = "wifi")]
pub const CYW43_43439A0: &cyw43::Aligned<cyw43::A4, [u8]> = cyw43::aligned_bytes!("../dist/cyw43-firmware/43439A0.bin");

/// CYW43xx SoC WiFi firmware country location matrix blob
///
/// # Important
/// Please note the licensing information from the [README.md](../README.md#license), as well as the licensing
/// information from <https://github.com/georgerobotics/cyw43-driver/tree/main/firmware>.
#[cfg(feature = "wifi")]
pub const CYW43_43439A0_CLM: &cyw43::Aligned<cyw43::A4, [u8]> =
    cyw43::aligned_bytes!("../dist/cyw43-firmware/43439A0_clm.bin");

/// CYW43xx SoC bluetooth firmware blob
///
/// # Important
/// Please note the licensing information from the [README.md](../README.md#license), as well as the licensing
/// information from <https://github.com/georgerobotics/cyw43-driver/tree/main/firmware>.
#[cfg(feature = "bluetooth")]
pub const CYW43_43439A0_BTFW: &cyw43::Aligned<cyw43::A4, [u8]> =
    cyw43::aligned_bytes!("../dist/cyw43-firmware/43439A0_btfw.bin");

/// NVRAM SoC non-volatile configuration data for the Wi‑Fi chip. In this repo, it’s not general MCU RAM — it’s
/// a small blob of board-specific settings that gets provided to the CYW43439 firmware during startup.
///
/// Its purpose is to tell the chip/firmware what hardware it is running on and how to tune/use it.
///
/// # Important
/// Please note the licensing information from the [README.md](../README.md#license), as well as the licensing
/// information from <https://github.com/georgerobotics/cyw43-driver/tree/main/firmware>.
#[cfg(feature = "nvram")]
pub const NVRAM_RP2040: &cyw43::Aligned<cyw43::A4, [u8]> =
    cyw43::aligned_bytes!("../dist/cyw43-firmware/nvram_rp2040.bin");
