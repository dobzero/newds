use std::io;
use std::io::Read;

#[derive(Debug)]
pub struct NdsFormat {
    pub game_title: String,
    pub game_code: u32,
    pub maker_id: u16,
    pub unit_code: u8,
    pub device_type: u8,
    pub card_size_v1: u8
}

impl NdsFormat {
    pub fn from_file(mut nds_file: impl Read) -> io::Result<Self> {
        let mut nds_title = [0u8; 4096];

        nds_file.read_exact(&mut nds_title)?;
        let title = String::from_utf8_lossy(&nds_title[0..12]).to_string();

        Ok(Self {
            game_title: title,
            game_code: u32::from_le_bytes((&nds_title[12..16]).try_into().unwrap()),
            maker_id: u16::from_le_bytes((&nds_title[16..18]).try_into().unwrap()),
            unit_code:nds_title[19],
            device_type:nds_title[20],
            card_size_v1:nds_title[21]
        })
    }
}