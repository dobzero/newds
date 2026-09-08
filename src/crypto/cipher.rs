use std::fs::File;
use std::os::unix::fs::FileExt;
use crate::crypto::key_code::KeyCode;
use crate::firmware_content::FirmwareContent;

pub struct Cipher {
    key_code : KeyCode,

    nds_arm7_bios: [u8; 0x1048],
}

impl Cipher {
    pub fn new(arm7_rom_file: File) -> Self {
        let key_code = KeyCode::new();
        let mut nds_:[u8; 0x1048] = [0; 0x1048];

        arm7_rom_file.read_exact_at(&mut nds_, 0x30).unwrap();

        assert_eq!(nds_[..4], [0x99, 0xD5, 0x20, 0x5F]);

        Cipher {
            key_code,
            nds_arm7_bios : nds_,
        }
    }
    pub fn decrypt_firmware(&mut self, content: FirmwareContent, buffer: &mut Vec<u8>) {
        let mut nds_key = self.nds_arm7_bios;

        self.key_code.init_keycode(content.id_code, 1, 0xC, &mut nds_key);
        self.key_code.enc_or_dec(&buffer[0x18..], false);

        self.key_code.init_keycode(content.id_code, 2, 0xC, &mut nds_key);
    }

}