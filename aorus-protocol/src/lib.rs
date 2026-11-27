pub mod utils;

pub const REPORT_LEN: usize = 6144;
pub const REPORT_ID: u8 = 0x99;

utils::id_enum! {
    /// These are the current known reverse-engineered operations
    pub enum Opcode: u8 {
        SensorPush = 0xE0,
        DisplaySettings = 0xE2,
        SetLayoutColors = 0xE4,
        SetLayout = 0xE7,
    }
}

utils::id_enum! {
    pub enum Layout: u8 {
        Enthusiast1 = 1,
        Enthusiast2 = 2,
        Enthusiast3 = 3,
        Enthusiast4 = 4,
        Video = 9,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum TempUnit {
    Celsius = 0,
    Fahrenheit = 1,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgb(pub u8, pub u8, pub u8);

#[derive(Clone, Debug)]
pub enum Command {
    SensorPush {
        cpu_temp: u8,
        cpu_usage: u8,
    },
    DisplaySettings {
        temp_unit: TempUnit,
    },
    SetLayoutColors {
        layout: Layout,
        zone_a: Rgb,
        zone_b: Rgb,
    },
    SetLayout {
        layout: Layout,
    },
}

fn header(op: Opcode) -> [u8; REPORT_LEN] {
    let mut buf = [0u8; REPORT_LEN];
    buf[0] = REPORT_ID;
    buf[1] = op as u8;
    buf
}

impl Command {
    pub fn encode(&self) -> [u8; REPORT_LEN] {
        match *self {
            Command::SensorPush {
                cpu_temp,
                cpu_usage,
            } => {
                let mut buf = header(Opcode::SensorPush);
                buf[3..12].copy_from_slice(&[
                    cpu_temp, 24, 0, // Cpu Ghz
                    0, // CPU tenths
                    0, 0, 0, cpu_usage, 0,
                ]);
                buf
            }
            Command::DisplaySettings { temp_unit } => {
                let mut buf = header(Opcode::DisplaySettings);
                buf[2..12].copy_from_slice(&[0, 0, 0, 0, 1, 0, 1, 0, temp_unit as u8, 5]);
                buf
            }
            Command::SetLayoutColors {
                layout,
                zone_a,
                zone_b,
            } => {
                let mut buf = header(Opcode::SetLayoutColors);
                buf[2] = layout as u8;
                buf[3..9]
                    .copy_from_slice(&[zone_a.0, zone_a.1, zone_a.2, zone_b.0, zone_b.1, zone_b.2]);
                buf
            }
            Command::SetLayout { layout } => {
                let mut buf = header(Opcode::SetLayout);
                buf[2] = layout as u8;
                buf
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn starts_with(buf: &[u8], expected: &[u8]) {
        assert_eq!(&buf[..expected.len()], expected);
        assert!(buf[expected.len()..].iter().all(|&x| x == 0));
    }

    #[test]
    fn celsius_matches_capture() {
        let cmd = Command::DisplaySettings {
            temp_unit: TempUnit::Celsius,
        };
        starts_with(
            &cmd.encode(),
            &[
                0x99,
                Opcode::DisplaySettings as u8,
                0,
                0,
                0,
                0,
                1,
                0,
                1,
                0,
                0,
                5,
            ],
        );
    }
}
