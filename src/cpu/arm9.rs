
pub struct Arm9 {
    low_registers: [u32; 8], // can be accessible trough thumb mode
    high_registers: [u32; 8],

    r13_pc : u32
}

impl Arm9 {
    pub fn new() -> Arm9 {
        Arm9 {
            low_registers: [0; 8],
            high_registers: [0; 8],
            r13_pc: 0,
        }
    }

    pub fn reset(&mut self) {

        self.low_registers.fill(0);
        self.high_registers = [0; 8];
        
        self.r13_pc = 0xFFFF0000
    }


}