use tokio::sync::mpsc;
use zbus::{fdo, interface};

use aorus_protocol::{Command, Layout, Rgb, TempUnit};

pub struct Interface {
    pub tx: mpsc::Sender<Command>,
}

#[interface(name = "io.github.devn1kov.AorusLcd.Device1")]
impl Interface {
    /// Colors as 0xRRGGBB
    async fn set_layout_colors(&self, layout: u8, a: u32, b: u32) -> fdo::Result<()> {
        let layout = Layout::try_from(layout)
            .map_err(|n| fdo::Error::InvalidArgs(format!("unsupported layout {n}")))?;

        self.send(Command::SetLayoutColors {
            layout,
            zone_a: rgb(a),
            zone_b: rgb(b),
        })
        .await
    }

    async fn set_unit(&self, unit: &str) -> fdo::Result<()> {
        let temp_unit = match unit {
            "C" | "c" => TempUnit::Celsius,
            "F" | "f" => TempUnit::Fahrenheit,
            _ => return Err(fdo::Error::InvalidArgs("unit must be C or F".into())),
        };
        self.send(Command::DisplaySettings { temp_unit }).await
    }

    async fn set_layout(&self, layout: u8) -> fdo::Result<()> {
        let layout = Layout::try_from(layout)
            .map_err(|n| fdo::Error::InvalidArgs(format!("unsupported layout {n}")))?;

        self.send(Command::SetLayout { layout }).await
    }
}

impl Interface {
    async fn send(&self, cmd: Command) -> fdo::Result<()> {
        self.tx
            .send(cmd)
            .await
            .map_err(|e| fdo::Error::Failed(e.to_string()))
    }
}

fn rgb(c: u32) -> Rgb {
    Rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}
