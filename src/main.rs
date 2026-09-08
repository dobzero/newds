use std::fs::File;
use std::io;

mod nds_format;
mod cpu;
pub mod crypto;
pub mod firmware;
pub mod firmware_content;

use cpu::arm9::Arm9;
use cpu::arm7::Arm7;
struct Context {
    main_cpu : Arm9,
    peripherals_cpu: Arm7,
}
impl Context {
    pub fn new() -> Context {
        Context {
            main_cpu: Arm9::new(),
            peripherals_cpu: Arm7::new(),
        }
    }
    pub fn reset_system(&mut self) {
        self.main_cpu.reset();
        self.peripherals_cpu.reset();
    }
}

fn main() -> io::Result<()> {
    let mut ds_emu = Context::new();

    ds_emu.reset_system();

    let file = File::open("/home/callsvc/DS/8cbf438d5a7c0d9acbe56a9b627ca6c5.nds")?;
    let nds_fmt = nds_format::NdsFormat::from_file(file)?;

    let nds_bios = File::open("/home/callsvc/DS/3c704824663ce26b6a1ed4d85238ae5b")?;
    let nds_bios_7 = File::open("/home/callsvc/DS/df692a80a5b1bc90728bc3dfc76cd948")?;
    let _firmware = firmware::Firmware::new(nds_bios, nds_bios_7);

    if  nds_fmt.device_type==1  ||
        nds_fmt.card_size_v1==1 ||
        nds_fmt.unit_code==2    ||
        nds_fmt.game_title==""  ||
        nds_fmt.game_code==0    ||
        nds_fmt.maker_id == 1 {
    }
    println!("{:?}", nds_fmt);
    Ok(())
}
