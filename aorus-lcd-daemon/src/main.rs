use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

mod interface;

use aorus_protocol::Command;
use tokio::{sync::mpsc, time};
use zbus::conn;

use crate::interface::Interface;

const HID_ID: &str = "HID_ID=0003:00001044:00007A4D";

const PUSH_INTERVAL: Duration = Duration::from_millis(1640);

fn find_hidraw() -> Option<PathBuf> {
    let entries = fs::read_dir("/sys/class/hidraw").ok()?.flatten();
    for entry in entries {
        let uevent = entry.path().join("device/uevent");
        let read = fs::read_to_string(&uevent);
        if read.map(|s| s.contains(HID_ID)).unwrap_or(false) {
            return Some(PathBuf::from("/dev").join(entry.file_name()));
        }
    }
    None
}

fn find_hwmon(name: &str) -> Option<PathBuf> {
    fs::read_dir("/sys/class/hwmon")
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| {
            fs::read_to_string(p.join("name"))
                .map(|n| n.trim() == name)
                .unwrap_or(false)
        })
}

fn read_cpu_temp(hwmon: &Path) -> Option<u8> {
    let raw = fs::read_to_string(hwmon.join("temp1_input")).ok()?;
    let milli: i32 = raw.trim().parse().ok()?;
    Some((milli / 1000).clamp(0, 255) as u8)
}

fn read_sensors(cpu: &Path) -> Command {
    let cpu_temp = read_cpu_temp(cpu);
    Command::SensorPush {
        cpu_temp: cpu_temp.unwrap_or(0),
        cpu_usage: 0, // TODO: Read usage
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let Some(hidraw) = find_hidraw() else {
        anyhow::bail!("Cannot find hidraw, probably because your device is incompatible (yet)");
    };
    let dev = Arc::new(File::options().write(true).open(hidraw)?);

    let (tx, rx) = mpsc::channel::<Command>(16);

    let conn = conn::Builder::session()
        .name("io.github.devn1kov.AorusLcd")
        .serve_at(
            "/io/github/devn1kov/AorusLcd/Device0",
            Interface { tx: tx.clone() },
        )
        .build()
        .await?;

    let device = tokio::spawn(device_task(dev, rx));

    tokio::signal::ctrl_c().await?;
    drop(conn);
    drop(tx);
    device.await.ok();

    Ok(())
}

async fn device_task(dev: Arc<File>, mut rx: mpsc::Receiver<Command>) {
    let mut tick = time::interval(PUSH_INTERVAL);
    tick.set_missed_tick_behavior(time::MissedTickBehavior::Skip);

    let cpu = find_hwmon("k10temp")
        .or_else(|| find_hwmon("coretemp"))
        .expect("no CPU sensor (k10temp or coretemp)");

    loop {
        let cmd = tokio::select! {
            _ = tick.tick() => read_sensors(&cpu),
            msg = rx.recv() => match msg {
                Some(cmd) => cmd,
                None => break,
            },
        };
        if let Err(e) = send(&dev, cmd).await {
            eprintln!("write failed: {e}");
        }
    }
}

async fn send(dev: &Arc<File>, cmd: Command) -> std::io::Result<()> {
    let dev = dev.clone();
    let buf = cmd.encode();
    tokio::task::spawn_blocking(move || (&*dev).write_all(&buf)).await?
}
