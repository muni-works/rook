//! USB 2.0 Full-Speed (12 Mbit/s, 64-byte bulk packets + ZLP) vendor-specific device
//! on `STM32H723VGT6` `PA11` (`USB_DM`) / `PA12` (`USB_DP`) -> USB-C `J3`.
//!
//! No ULPI PHY is present on `nerv` or `nerv-pro`, so every transfer is framed in
//! 64-byte FS bulk packets via [`nerv_proto::BulkReassembler`] and [`nerv_proto::BulkChunker`].

use embassy_stm32::usb::Driver;
use embassy_usb::driver::{Endpoint, EndpointIn, EndpointOut};
use embassy_usb::{Builder, Config};
use nerv_proto::usb_bulk::{BulkChunker, BulkReassembler, ReassembleEvent, USB_FS_MAX_PACKET};
use nerv_proto::wire::{
    HeadToNerv, NervToHead, ServiceCommand, MAGIC_HEAD_TO_NERV, MAGIC_SERVICE_CMD,
    MAX_WIRE_FRAME_BYTES,
};

/// USB VID/PID (development PID under pid.codes / muni-works allocation).
pub const USB_VID: u16 = 0x1209;
#[cfg(feature = "nerv")]
pub const USB_PID: u16 = 0x4E56; // "NV" - nerv mini
#[cfg(feature = "nerv-pro")]
pub const USB_PID: u16 = 0x4E50; // "NP" - nerv pro

/// Decoded inbound message from the Ipse host over USB bulk OUT.
#[allow(clippy::large_enum_variant)]
pub enum UsbInbound {
    HeadCommand(HeadToNerv),
    Service(ServiceCommand),
}

/// Static descriptor & endpoint buffers required by `embassy-usb`.
pub struct UsbBuffers {
    pub config_descriptor: [u8; 256],
    pub bos_descriptor: [u8; 256],
    pub msos_descriptor: [u8; 128],
    pub control_buf: [u8; 64],
}

impl UsbBuffers {
    pub const fn new() -> Self {
        Self {
            config_descriptor: [0; 256],
            bos_descriptor: [0; 256],
            msos_descriptor: [0; 128],
            control_buf: [0; 64],
        }
    }
}

/// Vendor-specific Full-Speed bulk IN/OUT endpoints (64-byte max packet).
pub struct NervUsbEndpoints<'d, D: embassy_usb::driver::Driver<'d>> {
    ep_out: D::EndpointOut,
    ep_in: D::EndpointIn,
    reassembler: BulkReassembler<MAX_WIRE_FRAME_BYTES>,
    tx_buf: [u8; MAX_WIRE_FRAME_BYTES],
}

impl<'d, D: embassy_usb::driver::Driver<'d>> NervUsbEndpoints<'d, D> {
    /// Wait until host enumerates the USB interface.
    pub async fn wait_connected(&mut self) {
        self.ep_out.wait_enabled().await;
        self.reassembler.reset();
    }

    /// Receive and validate the next complete multi-packet framed message from the host.
    pub async fn read_message(&mut self) -> Result<UsbInbound, embassy_usb::driver::EndpointError> {
        let mut pkt = [0u8; USB_FS_MAX_PACKET];
        loop {
            let n = self.ep_out.read(&mut pkt).await?;
            match self.reassembler.push_packet(&pkt[..n]) {
                ReassembleEvent::Incomplete | ReassembleEvent::OverflowDiscarded => {}
                ReassembleEvent::Complete(frame) => {
                    if frame.len() >= 2
                        && frame[0..2] == MAGIC_HEAD_TO_NERV
                        && let Ok(cmd) = HeadToNerv::decode(frame)
                    {
                        return Ok(UsbInbound::HeadCommand(cmd));
                    } else if frame.len() >= 2
                        && frame[0..2] == MAGIC_SERVICE_CMD
                        && let Ok((_seq, svc)) = ServiceCommand::decode(frame)
                    {
                        return Ok(UsbInbound::Service(svc));
                    }
                    // Bad magic, bad CRC32-C, NaN/Inf, or invalid flags: silently dropped!
                }
            }
        }
    }

    /// Encode and transmit a [`NervToHead`] telemetry frame over 64-byte bulk IN packets
    /// with automatic trailing ZLP whenever the encoded length is a multiple of 64 bytes.
    pub async fn send_telemetry(
        &mut self,
        tlm: &NervToHead,
    ) -> Result<(), embassy_usb::driver::EndpointError> {
        let Ok(n) = tlm.encode(&mut self.tx_buf) else {
            return Ok(());
        };
        for chunk in BulkChunker::new(&self.tx_buf[..n]) {
            self.ep_in.write(chunk).await?;
        }
        Ok(())
    }
}

/// Build the `embassy-usb` device and vendor-specific 64-byte bulk interface.
pub fn build_usb<'d>(
    driver: Driver<'d, embassy_stm32::peripherals::USB_OTG_HS>,
    bufs: &'d mut UsbBuffers,
) -> (
    embassy_usb::UsbDevice<'d, Driver<'d, embassy_stm32::peripherals::USB_OTG_HS>>,
    NervUsbEndpoints<'d, Driver<'d, embassy_stm32::peripherals::USB_OTG_HS>>,
) {
    let mut cfg = Config::new(USB_VID, USB_PID);
    cfg.manufacturer = Some("muni-works");
    #[cfg(feature = "nerv")]
    {
        cfg.product = Some("rook nerv spinal cord");
    }
    #[cfg(feature = "nerv-pro")]
    {
        cfg.product = Some("rook nerv-pro spinal cord");
    }
    cfg.serial_number = Some("ROOK-NERV-0001");
    cfg.max_power = 250; // 500 mA USB bench supply limit (TPS2116 mux)
    cfg.max_packet_size_0 = USB_FS_MAX_PACKET as u8;
    cfg.device_class = 0xFF;
    cfg.device_sub_class = 0x00;
    cfg.device_protocol = 0x00;

    let mut builder = Builder::new(
        driver,
        cfg,
        &mut bufs.config_descriptor,
        &mut bufs.bos_descriptor,
        &mut bufs.msos_descriptor,
        &mut bufs.control_buf,
    );

    let mut func = builder.function(0xFF, 0x00, 0x00);
    let mut iface = func.interface();
    let mut alt = iface.alt_setting(0xFF, 0x00, 0x00, None);
    let ep_out = alt.endpoint_bulk_out(None, USB_FS_MAX_PACKET as u16);
    let ep_in = alt.endpoint_bulk_in(None, USB_FS_MAX_PACKET as u16);
    drop(func);

    let usb_dev = builder.build();
    let endpoints = NervUsbEndpoints {
        ep_out,
        ep_in,
        reassembler: BulkReassembler::new(),
        tx_buf: [0u8; MAX_WIRE_FRAME_BYTES],
    };
    (usb_dev, endpoints)
}
