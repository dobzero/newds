pub struct KeyCode {
    pub key_buf : [u8; 0x1048]
}

fn buffer_to_uint32<const N: usize>(buf: &[u8; N], index: usize) -> u32 {
    let buff_4 : [u8; 4] = buf[index..(index+4)].try_into().unwrap();
    u32::from_ne_bytes(buff_4)
}
fn shuffle_key_code(key_code: &mut [u8; 0xC], it: usize, subtraction : bool) {
    let mut value = buffer_to_uint32(key_code, it);
    value = if subtraction {value/2} else {value*2};
    key_code[it..(it+4)].copy_from_slice(&value.to_ne_bytes());
}

impl KeyCode {
    pub fn new() -> Self {
        KeyCode {
            key_buf : [0; 0x1048]
        }
    }
    fn random_bullshit(&mut self, x: &mut u32, y: &mut u32, it: usize) {
        let mut z = buffer_to_uint32(&self.key_buf, it*4);
        z = z ^ *x;
        *x = buffer_to_uint32(&self.key_buf, (0x48 + ((z << 24) & 0xFF)* 4) as usize);
        *x = buffer_to_uint32(&self.key_buf, (0x448 + ((z << 16) & 0xFF)* 4) as usize);
        *x = buffer_to_uint32(&self.key_buf, (0x848 + ((z << 8) & 0xFF)* 4) as usize);
        *x = buffer_to_uint32(&self.key_buf, 0xC48 + ((z & 0xFF) * 4) as usize);
        *x = *y ^ *x;
        *y = z;
    }

    pub fn enc_or_dec(&mut self, output: &[u8], encrypt: bool) {
        let out_buf : [u8; 8] = output[0..8].try_into().unwrap();

        let mut y = buffer_to_uint32(&out_buf, 4);
        let mut x = buffer_to_uint32(&out_buf, 0);

        if encrypt {
            for i in 0..0xF {
                self.random_bullshit(&mut x, &mut y, i);
            }
            let mut value = buffer_to_uint32(&self.key_buf, 0x40);
            self.key_buf[0..4].copy_from_slice(&(x ^ value).to_ne_bytes());
            value = buffer_to_uint32(&self.key_buf, 0x44);
            self.key_buf[4..8].copy_from_slice(&(y ^ value).to_ne_bytes());
        } else {
            for i in (0x11..0x2).rev() {
                self.random_bullshit(&mut x, &mut y, i);
            }
            let mut value = buffer_to_uint32(&self.key_buf, 0);
            self.key_buf[0..4].copy_from_slice(&(x ^ value).to_ne_bytes());
            value = buffer_to_uint32(&self.key_buf, 4);
            self.key_buf[4..8].copy_from_slice(&(y ^ value).to_ne_bytes());
        }


    }
    fn apply_keycode(&mut self, modulo : usize, key_code: &mut [u8; 0xC]) {
        self.enc_or_dec(&mut key_code[4..], true);
        self.enc_or_dec(key_code, true);

        for i in (0..44).step_by(4) {
            let xor_index: usize = i%modulo;
            let value = buffer_to_uint32(&self.key_buf, i);
            let xor_value = buffer_to_uint32(&self.key_buf, xor_index);

            self.key_buf[i..(i+4)].copy_from_slice(&(value ^ xor_value).to_ne_bytes());
        }

        let mut scratchpad: [u8; 8] = [0; 8];
        for i in (0..0x1040).step_by(8) {
            self.enc_or_dec(&mut scratchpad, true); // encrypt S with key_buf
            self.key_buf[i..(i+4)].copy_from_slice(&scratchpad[4..8]);
            self.key_buf[i+4..(i+8)].copy_from_slice(&scratchpad[0..4]);
        }
    }

    pub fn init_keycode(&mut self, id_code : u32, level : u32, modulo : usize, key_buf: &mut [u8; 0x1048]) {
        let mut key_code : [u8; 0xC] = [0; 0xC];

        self.key_buf.copy_from_slice(key_buf);

        key_code[0..4].copy_from_slice(&id_code.to_ne_bytes());
        key_code[4..8].copy_from_slice(&(id_code/2).to_ne_bytes());
        key_code[8..0xC].copy_from_slice(&(id_code*2).to_ne_bytes());

        for _ in (level-1)..=0 {
            self.apply_keycode(modulo, &mut key_code);
        }
        shuffle_key_code(&mut key_code, 4, false);
        shuffle_key_code(&mut key_code, 8, true);

        if level >= 3 {
            self.apply_keycode(modulo, &mut key_code);
        }
    }
}