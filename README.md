# CPU Fan Controller

A GTK4 GUI application for controlling ASUS CPU fan curves via `asusctl`.

## Features

- Control CPU fan curve with adjustable aggressiveness slider
- Save custom curves to Quiet/Balanced/Performance profiles
- Real-time CPU temperature and fan RPM monitoring
- Preset configurations (Silent, Quiet default, etc.)
- Disable custom fan curves when needed

## Requirements

- Linux system with ASUS laptop
- `asusctl` installed and running
- GTK4 with Rust bindings

## Building

```bash
cargo build --release
```

## Usage

Run the application:

```bash
./target/release/cpu-fan-controller
```

Or install it system-wide:

```bash
sudo cp target/release/cpu-fan-controller /usr/local/bin/
```

## License

MIT