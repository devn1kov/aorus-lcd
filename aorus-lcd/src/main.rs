use clap::{Parser, Subcommand};

#[zbus::proxy(
    interface = "io.github.devn1kov.AorusLcd.Device1",
    default_service = "io.github.devn1kov.AorusLcd",
    default_path = "/io/github/devn1kov/AorusLcd/Device0"
)]
trait Interface {
    fn set_layout_colors(&self, layout: u8, a: u32, b: u32) -> zbus::Result<()>;
    fn set_unit(&self, unit: &str) -> zbus::Result<()>;
    fn set_layout(&self, layout: u8) -> zbus::Result<()>;
}

#[derive(Parser)]
struct Cli { #[command(subcommand)] cmd: Cmd }

#[derive(Subcommand)]
enum Cmd {
    /// aorus-lcd colors <layout_idx> ff0000 00ff00
    Colors { layout: u8, a: String, b: String },
    /// aorus-lcd unit c
    Unit { unit: String },
    /// aorus-lcd layout <idx>
    Layout { layout: u8 }
}

fn hex(s: &str) -> u32 {
    u32::from_str_radix(s.trim_start_matches('#'), 16).expect("color must be hex like ff0000")
}

fn main() -> zbus::Result<()> {
    let cli = Cli::parse();

    zbus::block_on(async {
        let conn = zbus::Connection::session().await?;
        let proxy = InterfaceProxy::new(&conn).await?;

        match cli.cmd {
            Cmd::Colors { layout, a, b } => proxy.set_layout_colors(layout, hex(&a), hex(&b)).await?,
            Cmd::Unit { unit } => proxy.set_unit(&unit).await?,
            Cmd::Layout { layout } => proxy.set_layout(layout).await?,
        }
        Ok(())
    })
}
