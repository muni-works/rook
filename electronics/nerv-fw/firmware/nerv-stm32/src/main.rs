//! `nerv` (rook mini) and `nerv-pro` (rook full) STM32H723VGT6 Embassy firmware.
//!
//! Select board variant at compile time via Cargo feature:
//! - `--features nerv` (default): rook mini (4 ports, 1 brake, 28 A cap, 25 motors)
//! - `--features nerv-pro`: rook full (5 ports, 2 brakes, 80 A cap, 31 motors, `U43 GPIO0` thigh fans)
//!
//! Every pin assignment is verified directly against `electronics/nerv/nerv.loon`
//! and `electronics/nerv-pro/nerv-pro.loon` (STM32H723VGT6 LQFP-100).

#![no_std]
#![no_main]

#[cfg(all(feature = "nerv", feature = "nerv-pro"))]
compile_error!("Enable exactly one of `nerv` or `nerv-pro`, not both.");

#[cfg(not(any(feature = "nerv", feature = "nerv-pro")))]
compile_error!("Enable either `nerv` or `nerv-pro` Cargo feature.");

mod adc;
mod clocks;
mod eeprom;
mod imu;
mod mcp2518fd;
mod usb;
mod watchdog;

use embassy_executor::Spawner;
use embassy_stm32::can::frame::Frame as FdCanFrame;
use embassy_stm32::can::{CanConfigurator, OperatingMode, RxBuf, TxBuf};
use embassy_stm32::gpio::{Input, Level, Output, Pull, Speed};
use embassy_stm32::i2c::{Config as I2cConfig, I2c};
use embassy_stm32::spi::{Config as SpiConfig, Spi};
use embassy_stm32::time::Hertz;
use embassy_stm32::usb::{Config as UsbDriverConfig, Driver as UsbDriver};
use embassy_stm32::{bind_interrupts, can, i2c, peripherals, usb as stm32_usb};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel::Channel;
use embassy_sync::signal::Signal;
use embassy_time::{Duration, Instant, Ticker, Timer};
use embedded_hal::digital::OutputPin;
use nerv_core::{BoardConfig, CanBusTx, HardwareInputs, HardwareOutputs, NervController};
use nerv_proto::{CanFrame, HeadToNerv, NervToHead, ServiceCommand, MAX_PORTS};
use static_cell::StaticCell;

bind_interrupts!(struct Irqs {
    OTG_HS => stm32_usb::InterruptHandler<peripherals::USB_OTG_HS>;
    FDCAN1_IT0 => can::IT0InterruptHandler<peripherals::FDCAN1>;
    FDCAN1_IT1 => can::IT1InterruptHandler<peripherals::FDCAN1>;
    FDCAN2_IT0 => can::IT0InterruptHandler<peripherals::FDCAN2>;
    FDCAN2_IT1 => can::IT1InterruptHandler<peripherals::FDCAN2>;
    FDCAN3_IT0 => can::IT0InterruptHandler<peripherals::FDCAN3>;
    FDCAN3_IT1 => can::IT1InterruptHandler<peripherals::FDCAN3>;
    I2C1_EV => i2c::EventInterruptHandler<peripherals::I2C1>;
    I2C1_ER => i2c::ErrorInterruptHandler<peripherals::I2C1>;
});

static USB_EP_OUT_BUF: StaticCell<[u8; 1024]> = StaticCell::new();
static USB_BUFS: StaticCell<usb::UsbBuffers> = StaticCell::new();

static CAN1_TX_BUF: StaticCell<TxBuf<16>> = StaticCell::new();
static CAN1_RX_BUF: StaticCell<RxBuf<16>> = StaticCell::new();
static CAN2_TX_BUF: StaticCell<TxBuf<16>> = StaticCell::new();
static CAN2_RX_BUF: StaticCell<RxBuf<16>> = StaticCell::new();
static CAN3_TX_BUF: StaticCell<TxBuf<16>> = StaticCell::new();
static CAN3_RX_BUF: StaticCell<RxBuf<16>> = StaticCell::new();

static HEAD_CMD_CH: Channel<CriticalSectionRawMutex, HeadToNerv, 2> = Channel::new();
static SERVICE_CMD_CH: Channel<CriticalSectionRawMutex, ServiceCommand, 2> = Channel::new();
static TELEMETRY_SIG: Signal<CriticalSectionRawMutex, NervToHead> = Signal::new();

/// High-priority 2 kHz (0.5 ms) hardware watchdog supervisor task.
/// Pets `IWDG1` (2.00 ms nominal / 2.18 ms max) so a hang releases all pins in <= 2.5 ms (`STATUS.md`).
#[embassy_executor::task]
async fn watchdog_supervisor_task() {
    let mut ticker = Ticker::every(Duration::from_micros(500));
    loop {
        ticker.next().await;
        watchdog::pet_iwdg();
    }
}

/// Runs the `embassy-usb` Full-Speed device state machine.
#[embassy_executor::task]
async fn usb_device_task(
    mut usb_dev: embassy_usb::UsbDevice<'static, UsbDriver<'static, peripherals::USB_OTG_HS>>,
) {
    usb_dev.run().await;
}

/// Handles USB bulk OUT (HeadToNerv / ServiceCommand) and bulk IN (NervToHead) transfers.
#[embassy_executor::task]
async fn usb_io_task(
    mut eps: usb::NervUsbEndpoints<'static, UsbDriver<'static, peripherals::USB_OTG_HS>>,
) {
    loop {
        eps.wait_connected().await;
        loop {
            match embassy_futures::select::select(eps.read_message(), TELEMETRY_SIG.wait()).await {
                embassy_futures::select::Either::First(Ok(usb::UsbInbound::HeadCommand(cmd))) => {
                    let _ = HEAD_CMD_CH.try_send(cmd);
                }
                embassy_futures::select::Either::First(Ok(usb::UsbInbound::Service(svc))) => {
                    let _ = SERVICE_CMD_CH.try_send(svc);
                }
                embassy_futures::select::Either::First(Err(_)) => break,
                embassy_futures::select::Either::Second(tlm) => {
                    if eps.send_telemetry(&tlm).await.is_err() {
                        break;
                    }
                }
            }
        }
    }
}

fn board_config() -> BoardConfig {
    #[cfg(feature = "nerv")]
    {
        BoardConfig::nerv_mini()
    }
    #[cfg(feature = "nerv-pro")]
    {
        BoardConfig::nerv_pro()
    }
}

fn to_fdcan_frame(f: &CanFrame) -> Option<FdCanFrame> {
    FdCanFrame::new_extended(f.id, &f.data[..f.len as usize]).ok()
}

fn from_fdcan_frame(f: &FdCanFrame) -> Option<CanFrame> {
    let id = match f.id() {
        embedded_can::Id::Extended(e) => e.as_raw(),
        embedded_can::Id::Standard(s) => s.as_raw() as u32,
    };
    let raw = f.data();
    let len = raw.len().min(8);
    let mut data = [0u8; 8];
    data[..len].copy_from_slice(&raw[..len]);
    Some(CanFrame {
        id,
        len: len as u8,
        data,
    })
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_stm32::init(clocks::stm32h723_config());

    // -------------------------------------------------------------------------
    // 1. Initialize ALL power-control outputs LOW BEFORE enabling any driver!
    //    Verified pinout from `nerv.loon` & `nerv-pro.loon` (LQFP-100):
    // -------------------------------------------------------------------------
    let mut bus_cut = Output::new(p.PE8, Level::Low, Speed::VeryHigh); // pin 38: BUS_CUT
    let mut hs_pch = Output::new(p.PD6, Level::Low, Speed::High); // pin 87: HS_PCH
    let mut hs_inpm = Output::new(p.PC13, Level::Low, Speed::High); // pin 7:  HS_INPM (never RTC/tamper!)
    let mut pp_go = Output::new(p.PE5, Level::Low, Speed::High); // pin 4:  PP_GO
    let mut pp_clk = Output::new(p.PB2, Level::Low, Speed::High); // pin 36: PP_CLK
    let mut stop_pre = Output::new(p.PC9, Level::High, Speed::High); // pin 66: STOP_PRE (active LOW!)
    let mut can_stby = Output::new(p.PD15, Level::Low, Speed::Low); // pin 62: CAN_STBY (LOW = normal)

    let mut p1_enm = Output::new(p.PE2, Level::Low, Speed::High); // pin 1:  P1_ENM
    let mut p2_enm = Output::new(p.PE6, Level::Low, Speed::High); // pin 5:  P2_ENM
    let mut p3_enm = Output::new(p.PC0, Level::Low, Speed::High); // pin 15: P3_ENM
    let mut p4_enm = Output::new(p.PA4, Level::Low, Speed::High); // pin 28: P4_ENM
    #[cfg(feature = "nerv-pro")]
    let mut p5_enm = Output::new(p.PE3, Level::Low, Speed::High); // pin 2:  P5_ENM

    // Digital safety inputs
    let stop_q = Input::new(p.PC8, Pull::None); // pin 65: STOP_Q
    let stop_clr = Input::new(p.PA10, Pull::None); // pin 69: STOP_CLR (10k ext pull-up R17)
    let btn_pwr = Input::new(p.PA15, Pull::None); // pin 77: BTN_PWR  (10k ext pull-up R65, active LOW)

    let p1_nch = Input::new(p.PE4, Pull::None); // pin 3:  P1_NCH
    let p2_nch = Input::new(p.PE9, Pull::None); // pin 39: P2_NCH
    let p3_nch = Input::new(p.PE10, Pull::None); // pin 40: P3_NCH
    let p4_nch = Input::new(p.PB11, Pull::None); // pin 47: P4_NCH
    #[cfg(feature = "nerv-pro")]
    let p5_nch = Input::new(p.PE12, Pull::None); // pin 42: P5_NCH

    let p1_off = Input::new(p.PE7, Pull::None); // pin 37: P1_OFF
    let p2_off = Input::new(p.PE13, Pull::None); // pin 43: P2_OFF
    let p3_off = Input::new(p.PE11, Pull::None); // pin 41: P3_OFF
    let p4_off = Input::new(p.PB12, Pull::None); // pin 51: P4_OFF
    #[cfg(feature = "nerv-pro")]
    let p5_off = Input::new(p.PE14, Pull::None); // pin 44: P5_OFF
    #[cfg(feature = "nerv-pro")]
    let chg_pg = Input::new(p.PE15, Pull::None); // pin 45: CHG_PG

    // STATUS.md: spare pins (including PB3 & PB4) stay in analog mode (reset default on H7;
    // dropping PB3/PB4 explicitly unconfigured leaves them High-Z analog after disabling JTAG).
    let _ = (p.PB3, p.PB4);

    // -------------------------------------------------------------------------
    // 2. I2C1 (`PB8`/`PB9`) -> `U27` 24AA02E48 persistent EEPROM load
    // -------------------------------------------------------------------------
    let mut i2c1 = I2c::new_blocking(p.I2C1, p.PB8, p.PB9, I2cConfig::default());
    let eeprom_store = eeprom::load_storage(&mut i2c1);

    // -------------------------------------------------------------------------
    // 3. SPI1 (`PA5` SCK, `PA6` MISO, `PD7` MOSI) -> `U26` IMU + `U18` (+ `U43`) MCP2518FD
    // -------------------------------------------------------------------------
    let mut spi1_cfg = SpiConfig::default();
    spi1_cfg.frequency = Hertz(10_000_000);
    let mut spi1 = Spi::new_blocking(p.SPI1, p.PA5, p.PD7, p.PA6, spi1_cfg);

    let imu_cs = Output::new(p.PD5, Level::High, Speed::High); // pin 86: IMU_CS
    let _imu_int = Input::new(p.PD4, Pull::None); // pin 85: IMU_INT
    let mut imu_dev = imu::Ism330dhcx::new(imu_cs);
    let _ = imu_dev.init(&mut spi1);

    let canx4_cs = Output::new(p.PC12, Level::High, Speed::VeryHigh); // pin 80: CANX4_CS (`U18`)
    let _canx_int = Input::new(p.PD2, Pull::None); // pin 83: CANX_INT (wired-OR open-drain)
    let mut mcp_u18 = mcp2518fd::Mcp2518fd::new(canx4_cs);
    let _ = mcp_u18.init(&mut spi1);

    #[cfg(feature = "nerv-pro")]
    let mut mcp_u43 = {
        let canx5_cs = Output::new(p.PD8, Level::High, Speed::VeryHigh); // pin 55: CANX5_CS (`U43`)
        let mut dev = mcp2518fd::Mcp2518fd::new(canx5_cs);
        // Configures U43 pin 9 (GPIO0 = FAN_ON) as output LOW immediately after power-on!
        let _ = dev.init(&mut spi1);
        dev
    };

    // -------------------------------------------------------------------------
    // 4. On-chip FDCAN1 (`PD0`/`PD1`), FDCAN2 (`PB5`/`PB6`), FDCAN3 (`PD12`/`PD13`) @ 1 Mbit/s
    // -------------------------------------------------------------------------
    let mut fdcan1_cfg = CanConfigurator::new(p.FDCAN1, p.PD0, p.PD1, Irqs);
    fdcan1_cfg.set_bitrate(1_000_000);
    let fdcan1 = fdcan1_cfg
        .start(OperatingMode::NormalOperationMode)
        .buffered(
            CAN1_TX_BUF.init(TxBuf::new()),
            CAN1_RX_BUF.init(RxBuf::new()),
        );
    let mut can1_tx = fdcan1.writer();
    let can1_rx = fdcan1.reader();

    let mut fdcan2_cfg = CanConfigurator::new(p.FDCAN2, p.PB5, p.PB6, Irqs);
    fdcan2_cfg.set_bitrate(1_000_000);
    let fdcan2 = fdcan2_cfg
        .start(OperatingMode::NormalOperationMode)
        .buffered(
            CAN2_TX_BUF.init(TxBuf::new()),
            CAN2_RX_BUF.init(RxBuf::new()),
        );
    let mut can2_tx = fdcan2.writer();
    let can2_rx = fdcan2.reader();

    let mut fdcan3_cfg = CanConfigurator::new(p.FDCAN3, p.PD12, p.PD13, Irqs);
    fdcan3_cfg.set_bitrate(1_000_000);
    let fdcan3 = fdcan3_cfg
        .start(OperatingMode::NormalOperationMode)
        .buffered(
            CAN3_TX_BUF.init(TxBuf::new()),
            CAN3_RX_BUF.init(RxBuf::new()),
        );
    let mut can3_tx = fdcan3.writer();
    let can3_rx = fdcan3.reader();

    // -------------------------------------------------------------------------
    // 5. ADC1 & ADC3 (all voltages, currents, brake monitors, VREFINT, die temp)
    // -------------------------------------------------------------------------
    let mut board_adc = adc::BoardAdc::new(
        p.ADC1,
        p.ADC3,
        p.PA0,
        p.PA1,
        p.PA2,
        p.PA3,
        p.PB0,
        p.PB1,
        p.PC1,
        p.PC2,
        p.PC3,
        #[cfg(feature = "nerv-pro")]
        p.PA7,
        #[cfg(feature = "nerv-pro")]
        p.PC4,
        #[cfg(feature = "nerv-pro")]
        p.PC5,
    );

    // -------------------------------------------------------------------------
    // 6. USB 2.0 Full-Speed Device (`PA11`/`PA12` -> USB-C `J3`, 64 B bulk + ZLP)
    // -------------------------------------------------------------------------
    let ep_out_buf = USB_EP_OUT_BUF.init([0u8; 1024]);
    let usb_bufs = USB_BUFS.init(usb::UsbBuffers::new());
    let mut usb_cfg = UsbDriverConfig::default();
    usb_cfg.vbus_detection = false;
    let usb_driver = UsbDriver::new_fs(p.USB_OTG_HS, Irqs, p.PA12, p.PA11, ep_out_buf, usb_cfg);
    let (usb_dev, usb_eps) = usb::build_usb(usb_driver, usb_bufs);

    spawner.spawn(usb_device_task(usb_dev).unwrap());
    spawner.spawn(usb_io_task(usb_eps).unwrap());

    // -------------------------------------------------------------------------
    // 7. Start 2 ms Independent Watchdog (IWDG1) BEFORE main breaker can ever close!
    // -------------------------------------------------------------------------
    watchdog::start_iwdg_2ms();
    spawner.spawn(watchdog_supervisor_task().unwrap());

    // -------------------------------------------------------------------------
    // 8. 200 Hz (5 ms) Real-Time Control & Safety Loop
    // -------------------------------------------------------------------------
    let cfg = board_config();
    let mut ctrl = NervController::new(cfg, eeprom_store);
    let mut can_tx = CanBusTx::new();
    let mut loop_ticker = Ticker::every(Duration::from_millis(5));
    let mut last_outputs = HardwareOutputs::safe_off();

    loop {
        loop_ticker.next().await;
        let now_ms = Instant::now().as_millis();

        // Drain any inbound USB HeadToNerv or ServiceCommand frames
        while let Ok(cmd) = HEAD_CMD_CH.try_receive() {
            ctrl.on_head_command(cmd, now_ms);
        }
        while let Ok(svc) = SERVICE_CMD_CH.try_receive() {
            let _ = ctrl.on_service_command(svc);
        }

        // Sample ADC + IMU + digital inputs
        let analog = board_adc.sample(&cfg);
        let imu_sample = imu_dev.read_sample(&mut spi1).unwrap_or_default();
        // STATUS.md: board temp = higher of U7 (STM32 die) and U26 (ISM330DHCX)
        let board_temp_c = if analog.mcu_temp_c > imu_sample.temp_c {
            analog.mcu_temp_c
        } else {
            imu_sample.temp_c
        };

        let mut port_nch = [true; MAX_PORTS];
        port_nch[0] = p1_nch.is_high();
        port_nch[1] = p2_nch.is_high();
        port_nch[2] = p3_nch.is_high();
        port_nch[3] = p4_nch.is_high();
        #[cfg(feature = "nerv-pro")]
        {
            port_nch[4] = p5_nch.is_high();
        }

        let mut port_off = [true; MAX_PORTS];
        port_off[0] = p1_off.is_high();
        port_off[1] = p2_off.is_high();
        port_off[2] = p3_off.is_high();
        port_off[3] = p4_off.is_high();
        #[cfg(feature = "nerv-pro")]
        {
            port_off[4] = p5_off.is_high();
        }

        #[cfg(feature = "nerv-pro")]
        let chg_pg_high = chg_pg.is_high();
        #[cfg(not(feature = "nerv-pro"))]
        let chg_pg_high = false;

        let inputs = HardwareInputs {
            now_ms,
            v_in_v: analog.v_in_v,
            v_bus_v: analog.v_bus_v,
            i_total_a: analog.i_total_a,
            port_i_a: analog.port_i_a,
            brk_ok_v: analog.brk_ok_v,
            brk_vs_v: analog.brk_vs_v,
            port_nch,
            port_off,
            stop_q: stop_q.is_high(),
            stop_clr: stop_clr.is_high(),
            btn_pwr_pressed: btn_pwr.is_low(),
            chg_pg: chg_pg_high,
            board_temp_c,
            imu_gyro_rad_s: imu_sample.gyro_rad_s,
            imu_accel_m_s2: imu_sample.accel_m_s2,
        };

        // Drain inbound CAN frames across all 4 (or 5) buses before running controller tick
        while let Ok(Ok(env)) = can1_rx.try_receive() {
            if let Some(cf) = from_fdcan_frame(&env.frame) {
                ctrl.on_can_rx(0, &cf, &inputs, &mut can_tx);
            }
        }
        while let Ok(Ok(env)) = can2_rx.try_receive() {
            if let Some(cf) = from_fdcan_frame(&env.frame) {
                ctrl.on_can_rx(1, &cf, &inputs, &mut can_tx);
            }
        }
        while let Ok(Ok(env)) = can3_rx.try_receive() {
            if let Some(cf) = from_fdcan_frame(&env.frame) {
                ctrl.on_can_rx(2, &cf, &inputs, &mut can_tx);
            }
        }
        while let Ok(Some(cf)) = mcp_u18.receive(&mut spi1) {
            ctrl.on_can_rx(3, &cf, &inputs, &mut can_tx);
        }
        #[cfg(feature = "nerv-pro")]
        while let Ok(Some(cf)) = mcp_u43.receive(&mut spi1) {
            ctrl.on_can_rx(4, &cf, &inputs, &mut can_tx);
        }

        // Execute 5 ms safety & control tick
        let tick = ctrl.tick(&inputs, &mut can_tx);
        let out = tick.outputs;

        // Apply physical GPIO outputs
        let _ = bus_cut.set_state(out.bus_cut.into());
        let _ = hs_pch.set_state(out.hs_pch.into());
        let _ = hs_inpm.set_state(out.hs_inpm.into());
        let _ = pp_go.set_state(out.pp_go.into());
        let _ = can_stby.set_state(out.can_stby.into());

        // Active-LOW STOP_PRE pulse (only possible from local hardware button path!)
        if out.stop_pre_pulse {
            stop_pre.set_low();
            Timer::after_micros(20).await;
            stop_pre.set_high();
        } else {
            stop_pre.set_high();
        }

        let _ = p1_enm.set_state(out.port_enm[0].into());
        let _ = p2_enm.set_state(out.port_enm[1].into());
        let _ = p3_enm.set_state(out.port_enm[2].into());
        let _ = p4_enm.set_state(out.port_enm[3].into());
        #[cfg(feature = "nerv-pro")]
        let _ = p5_enm.set_state(out.port_enm[4].into());

        // Rising-edge PP_CLK pulse to clock U31-U34 (U35) hardware port-lock flip-flops
        if out.pp_clk_pulse && !last_outputs.pp_clk_pulse {
            pp_clk.set_high();
            Timer::after_micros(10).await;
            pp_clk.set_low();
        } else {
            pp_clk.set_low();
        }

        // Drive `nerv-pro` thigh fans on `U43` pin 9 (`GPIO0` = `FAN_ON`)
        #[cfg(feature = "nerv-pro")]
        {
            let _ = mcp_u43.set_gpio0(&mut spi1, out.fans_on);
        }

        last_outputs = out;

        // Flush outbound CAN frames across all 4 (or 5) buses
        for item in can_tx.as_slice() {
            match item.bus {
                0 => {
                    if let Some(f) = to_fdcan_frame(&item.frame) {
                        let _ = can1_tx.try_write(f);
                    }
                }
                1 => {
                    if let Some(f) = to_fdcan_frame(&item.frame) {
                        let _ = can2_tx.try_write(f);
                    }
                }
                2 => {
                    if let Some(f) = to_fdcan_frame(&item.frame) {
                        let _ = can3_tx.try_write(f);
                    }
                }
                3 => {
                    let _ = mcp_u18.transmit(&mut spi1, &item.frame);
                }
                #[cfg(feature = "nerv-pro")]
                4 => {
                    let _ = mcp_u43.transmit(&mut spi1, &item.frame);
                }
                _ => {}
            }
        }
        can_tx.clear();

        // Persist updated EEPROM record when needed (safe when breaker/ports off or non-blocking on 5 ms scale)
        if tick.eeprom_dirty {
            let snapshot = *ctrl.eeprom_storage();
            if eeprom::save_storage(&mut i2c1, &snapshot).await.is_ok() {
                ctrl.clear_eeprom_dirty_flag();
            }
        }

        // Publish 200 Hz telemetry frame over USB bulk IN
        TELEMETRY_SIG.signal(tick.telemetry);
    }
}
