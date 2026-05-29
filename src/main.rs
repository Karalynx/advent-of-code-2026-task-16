
mod tile;
mod contraption;

use std::{env, fs::File, io::{self, Read}};
use contraption::Contraption;
use tile::Direction;

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();

    if 2 != args.len() {
        eprintln!("Must specify data file");
        return Ok(())
    }

    let mut file = File::open(&args[1])?;

    let mut data = String::new();
    file.read_to_string(&mut data)?;

    let mut contraption = data.parse::<Contraption>()
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    
    contraption.launch_beam(0, 0, Direction::Right);

    println!("{}", contraption);

    Ok(())
}
