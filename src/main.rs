use std::fs::File;
use std::io;

mod nds_format;

fn main() -> io::Result<()> {
    let file = File::open("/home/callsvc/NDS/Mario Kart DS (USA) (En,Fr,De,Es,It).nds")?;
    let nds_fmt = nds_format::NdsFormat::from_file(file)?;
    println!("{:?}", nds_fmt);
    Ok(())
}
