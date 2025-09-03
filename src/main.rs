use i2cdev::linux::LinuxI2CDevice;
use i2cdev::core::I2CDevice;
use clap::{Parser, Subcommand};
use std::{io, fs};
use std::thread::sleep;
use std::time::Duration;
use std::path::PathBuf;

fn find_i2cdev() -> io::Result<PathBuf> {
    fs::read_dir("/sys/devices/platform/soc@0/bc0000.geniqup/b94000.i2c")?
        .flatten()
        .map(|entry| PathBuf::from(entry.file_name()).file_name().unwrap().to_owned() )
        .find(|name| name.to_str().unwrap().starts_with("i2c-"))
        .map(|path| PathBuf::from("/dev/").join(path))
        .ok_or(io::Error::new(io::ErrorKind::NotFound, "Failed to find i2c bus"))
}

fn set_reg(dev: &mut LinuxI2CDevice, num: u8, val: &[u8]) {
    let mut i2c_data = Vec::<u8>::with_capacity(1 + val.len());
    i2c_data.push(num);
    for i in val {
        i2c_data.push(*i);
    }
    dev.write(&i2c_data).unwrap();
    sleep(Duration::from_millis(10));
}

fn ecwb(dev: &mut LinuxI2CDevice, a1: u8, a2: u8, val: u8) {
    set_reg(dev, 0x10, &[a1, a2]);
    set_reg(dev, 0x11, &[val]);
}

fn ecrb(dev: &mut LinuxI2CDevice, num: &[u8]) -> u8 {
    set_reg(dev, 0x10, num);
    let mut data = Vec::<u8>::with_capacity(1);
    data.resize(1, 0u8);
    dev.write(&[0x11]).unwrap();
    dev.read(&mut data).unwrap();
    return data[0];
}

fn eccr(dev: &mut LinuxI2CDevice, a1: u8, a2: u8) -> u8 {
    ecwb(dev, 0xc4, 0x31, a2);
    ecwb(dev, 0xc4, 0x30, a1);
    let val = ecrb(dev, &[0xc4, 0x32]);
    ecwb(dev, 0xc4, 0x32, 0x00);
    val
}

#[derive(Parser, Debug)]
struct Args {
    #[command(subcommand)]
    cmd: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    Eccw {
        #[arg(value_parser = hex_parse)]
        a1: u8,
        #[arg(value_parser = hex_parse)]
        a2: u8,
        #[arg(value_parser = hex_parse)]
        val: u8,
    },
    Eccr {
        #[arg(value_parser = hex_parse)]
        a1: u8,
        #[arg(value_parser = hex_parse)]
        a2: u8,
    },
    Ecrb {
        #[arg(value_parser = hex_parse)]
        a1: u8,
        #[arg(value_parser = hex_parse)]
        a2: u8,
    },
    Ecwb {
        #[arg(value_parser = hex_parse)]
        a1: u8,
        #[arg(value_parser = hex_parse)]
        a2: u8,
        #[arg(value_parser = hex_parse)]
        val: u8,
    },
}

#[derive(thiserror::Error, Debug)]
enum CliError {
    #[error("invalid number")]
    InvalidNum
}

fn hex_parse(s: &str) -> Result<u8, CliError> {
    u8::from_str_radix(&s[2..], 16).map_err(|_| CliError::InvalidNum)
}

fn main() {
    let args = Args::parse();

    let path = find_i2cdev()
        .expect("Couldn't find i2c interface connected to EC, consider enabling i2c5 bus in the dts");
    //println!("Using i2c device {:?}", path);

    let mut dev = LinuxI2CDevice::new(path, 0x5B)
        .expect("Couldn't open the i2c interface connected to the EC, consider loading i2c-dev or running this program as root");
    match args.cmd {
        Command::Eccw{a1, a2, val} => {
            ecwb(&mut dev, 0xC4, 0x31, a2);
            ecwb(&mut dev, 0xC4, 0x32, val);
            ecwb(&mut dev, 0xC4, 0x30, a1);
        }
        Command::Ecrb{a1, a2} => {
            println!("0x{:x}", ecrb(&mut dev, &[a1, a2]));
        }
        Command::Ecwb{a1, a2, val} => ecwb(&mut dev, a1, a2, val),
        Command::Eccr{a1, a2} => println!("0x{:x}", eccr(&mut dev, a1, a2)),
    }

}
