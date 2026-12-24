> [!NOTE]
> This is technically in its "beta" / early stages, so any issues / problems create an [issue](https://github.com/100121108/lycoris/issues).
> Xbox/PS4 support will be added some time after Christmas.

# lycoris

A open-source alternative to [Arcai's](https://www.arcai.com/) **PS5 Lock** functionality.

![lycoris preview](docs/images/lycoris-preview.png)

## How it works

![architecture](docs/images/architecture-light.png#gh-light-mode-only)
![architecture](docs/images/architecture-dark.png#gh-dark-mode-only)

## Installation

Download the latest build for your OS from the [Releases](https://github.com/100121108/lycoris/releases) page, or build from source:

```
git clone https://github.com/100121108/lycoris.git
cd lycoris
cargo build --release
```

The binary is at `target/release/lycoris-oss` (`lycoris-oss.exe` on Windows).

## Usage

lycoris runs its own DNS server and TLS proxy on your machine, so it needs to bind ports 53 and 443. On Linux/macOS run it with `sudo`; on Windows no elevation is required.

```
sudo ./lycoris-oss
```

If elevation is required and missing, lycoris shows an alert on startup and exits.

### Setup

On first launch you'll be asked for:

- **Local IP Address** — auto-detected, editable.
- **Upstream DNS** — defaults to `1.1.1.1`, editable.

Point your console's DNS settings at the Local IP Address shown here.

### Main screen

- **Locks** — toggle a console lock on/off. Only one can be active at a time. PS4/Xbox locks are not implemented yet.
- **Connection** — shows the Local IP/Upstream DNS/status, and a table of client IPs that have queried the DNS server with when each was last seen.
- **Logging** — toggle which categories of log lines show up below (DNS Queries, DNS Redirects, TLS Connections, TLS AppData).

Navigate with `tab` (switch panel), `up`/`down` (select), `enter`/`space` (toggle), `q` to quit.
