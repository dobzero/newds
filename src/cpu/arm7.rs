
pub struct Arm7 {
    pc: u32
}
impl Arm7 {

    pub fn new() -> Arm7 {
        Arm7 { pc: 0 }
    }

    pub fn reset(&mut self) {
        self.pc = 0x00000000;
    }
}