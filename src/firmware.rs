use std::fs::File;
use std::os::unix::fs::FileExt;
use crate::crypto::cipher::Cipher;
use crate::firmware_content::FirmwareContent;

pub struct Firmware {
    _cipher: Cipher
}

// https://problemkaputt.de/gbatek.htm#dscartridgesencryptionfirmware
// https://www.retroisle.com/others/nintendods/Technical/Firmware/dsfirmware.php
impl Firmware {
    pub fn new(firmware_file: File, rom_7_file: File) -> Self {
        let mut buffer = vec![0; 16*4096];
        firmware_file.read_exact_at(&mut buffer, 0).unwrap();
        let firm_content = FirmwareContent {
            crc_16_3_4: 0,
            crc_16_1_2: 0,
            id_code : u32::from_le_bytes(buffer[0x8..0xC].try_into().unwrap()),
        };

        let mut cipher = Cipher::new(rom_7_file);
        cipher.decrypt_firmware(firm_content, &mut buffer);
        Firmware {
            _cipher : cipher,
        }
    }
}