# AorusLCD
> Linux driver for the LCD on the GIGABYTE AORUS WATERFORCE X coolers.
> Not affiliated with GIGABYTE.

https://github.com/user-attachments/assets/97a6896a-53f6-4e72-84e2-2d50ce41db89

## What is this?
This is a simple driver that allows you to control your Aorus Waterforce X cooler's LCD from Linux.
It is written in Rust and consists of three crates:
1. `aorus-lcd-daemon`: The Daemon, it sends the sensors' data into the LCD and also exposes a D-Bus interface for the commands
2. `aorus-lcd`: The CLI, this is what you will use to send the commands to the daemon.
3. `aorus-protocol`: The reverse-engineered operations lib

⚠️ Note: This has only been tested on the AORUS WATERFORCE X 360 because I have no way of testing the other models, also take into account the Safety and Contributing sections of this readme.

## Why?
There isn't currently any implementation for the Waterforce X coolers LCD on Linux. The fans and pump do work fine but I was never able to control the attached LCD screen.

## Safety
The driver only sends LCD commands seen in GCC's own traffic, it never sends pump or fan commands, and **cooling is unaffected**.

## What currently works
- [x] Live CPU temperature, clock and usage
- [x] Layout switching (Enthusiast 1-4)
- [x] D-Bus API and CLI
- [ ] GIF/Video upload and delete (the GIF must be converted to video before uploading)
- [ ] Layout-specific settings (toggle between cpu/liquid/usage etc)
- [ ] Proper System bus / multi-user

## Installation & Usage
Currently, you can only built it from source
### Requirements
- Linux 6.8 or newer
- Rust toolchain ([rustup](https://rustup.rs))
- `make`
### Build and install
```bash
git clone https://github.com/devn1kov/aorus-lcd
cd aorus-lcd
make install
```

>Run `make install` as your normal user, **not** with `sudo`. It asks for
your password when it needs it, and the daemon must be installed as a
service for your own user, a proper system bus is on the roadmap.


This installs:
- `aorus-lcd-daemon` and `aorus-lcd` to `/usr/local/bin`
- a udev rule that gives your user access to the cooler without root
- a systemd user service that starts the daemon when you log in

### Usage

```bash
aorus-lcd layout 4                 # switch layout (1-4)
aorus-lcd colors 4 ff0000 00ff00   # set the two layout colors for layout 4
aorus-lcd unit c                   # °C or °F
aorus-lcd --help                   # all commands
```

## Contributing
This driver was built by reverse-engineering the USB traffic between GIGABYTE Control Center and the cooler. Some parts of the protocol are still unknown. Captures and test reports are the most useful contributions right now
### Test it on your own model

The whole WATERFORCE X family uses the same USB ID (`1044:7a4d`), so the driver should work on all of them. So far it has only been tested on the X360:

| Model                  | Status                       |
| ---------------------- | ---------------------------- |
| AORUS WATERFORCE X 360 | ✅ Tested                     |
| AORUS WATERFORCE X 280 | ❓ Untested, expected to work |
| AORUS WATERFORCE X 240 | ❓ Untested, expected to work |

> Other LCD models (WATERFORCE X II, Elite, Eagle, Ice…) likely use a
different USB ID and protocol and are **not supported**. Captures from
them are very welcome.

If you own any of the models above please open an issue with:
- your model and `lsusb | grep 1044`
- which features work (sensors, layouts, colors, unit, video)
- anything that looks "wrong" or "different", like the layout appearance or screen resolution
- any errors or firmware hangs

Please **don't send guessed or random commands** to your cooler while experimenting. The same USB interface also controls the pump and fans, and the firmware can sometimes reset when it gets unexpected requests. Only replay bytes you have seen GCC send, and keep `watch -n1 sensors` open while testing.
### Help decode unknown commands

Some parts of the protocol are not fully understood yet.

> TODO: Protocol page

For capturing use Wireshark with USBPCap and make sure you are recording a single change per recording on GCC, this makes it a lot easier to identify the commands sent and received by the cooler (step-by-step tutorial coming soon)

### Graphical Interface

Would be cool to have some sort of UI that can talk to D-Bus directly

### Code contributions

- New protocol features go in `aorus-protocol`, with a **unit test built from real captured bytes**, so the encoding is proven to match GCC exactly.
- Run `cargo fmt`, `cargo clippy` and `cargo test` before opening a PR.

## AI disclaimer
All of the code and docs from this repository are written by me, AI was used only to help analyzing the Wireshark logs and learning the D-Bus related topics.
