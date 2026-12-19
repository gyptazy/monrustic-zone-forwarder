# Monrustic - Because easy monitoring is fantastic!
## Monrustic Zone Forwarder
<img align="left" src="https://i.ibb.co/Vcn48x8Q/monrustic.png"/>

<br clear="left">

<p float="center">
  <img src="https://img.shields.io/github/license/gyptazy/monrustic-zone-forwarder"/>
  <img src="https://img.shields.io/github/contributors/gyptazy/monrustic-zone-forwarder"/>
  <img src="https://img.shields.io/github/last-commit/gyptazy/monrustic-zone-forwarder/main"/>
  <img src="https://img.shields.io/github/issues-raw/gyptazy/monrustic-zone-forwarder"/>
  <img src="https://img.shields.io/github/issues-pr/gyptazy/monrustic-zone-forwarder"/>
</p>

The zone forwarder of [Monrustic](https://monrustic.net), a lightweight monitoring system written in Rust. It acts as a transparent TCP relay at the boundary of a microsegmented network zone: agents inside the zone connect to the forwarder, and the forwarder passes those connections on to the Monrustic server. Requires a running [Monrustic server](https://github.com/gyptazy/monrustic-server) instance.

## TOC
- [How it works](#how-it-works)
- [Quick Start (on Debian)](#quick-start-on-debian)
- [Installation](#installation)
  - [Debian Repository](#debian-repository)
  - [Debian Package](#debian-package)
  - [RedHat Package](#redhat-package)
  - [Manual Installation](#manual-installation)
  - [Container Image](#container-image)
  - [From Source](#from-source)
  - [Package Contents](#package-contents)
- [Ports & Firewalling](#ports--firewalling)
- [Documentation](#documentation)
  - [Configuration](#configuration)
  - [Access Control](#access-control)
- [Docs](#docs)
- [License](#license)
- [Community & Support](#community--support)
- [Author](#author)

## How it works
Monrustic agents normally connect directly to the server (TCP port **7071**). In networks with microsegmentation, agents in an isolated zone may not be allowed to reach the server directly. The zone forwarder sits at the zone boundary and solves this:

* Agents in the zone connect to the forwarder on TCP port **7071** instead of the server.
* The forwarder opens a matching connection to the upstream Monrustic server and relays the raw bytes in both directions.
* The [Noise protocol](https://noiseprotocol.org/) handshake (`Noise_IK_25519_ChaChaPoly_BLAKE2s`) is completed **end-to-end between the agent and the server**. The forwarder moves bytes and cannot decrypt any agent traffic.
* The server authenticates each agent by its Noise public key, exactly as if the agent had connected directly.

**No key changes are needed.** Agents only change the `server:` address in their configuration to point at the forwarder. The `server_public_key` stays the real server's public key — unchanged.

```
[ Agent A ]──┐
[ Agent B ]──┼──► Zone Forwarder :7071 ──► Monrustic Server :7071
[ Agent C ]──┘      (zone boundary)          (central server)
```

## Quick Start (on Debian)
The zone forwarder can be installed in minutes on an already running Debian system.

**1. Install the forwarder:**
```sh
wget https://github.com/gyptazy/monrustic-zone-forwarder/releases/download/v0.4.0/monrustic-zone-forwarder_0.4.0-1_amd64.deb
apt-get -y install ./monrustic-zone-forwarder_0.4.0-1_amd64.deb
```

**2. Set the upstream server** in `/etc/monrustic/forwarder.yaml`:
```yaml
upstream: "monitoring.example.com:7071"
```

**3. Start the forwarder:**
```sh
systemctl start monrustic-zone-forwarder
journalctl -u monrustic-zone-forwarder -f    # expect: listening for agent connections on 0.0.0.0:7071
```

**4. Point agents at the forwarder.** On each agent in the zone, change only `server:` in `/etc/monrustic/agent.yaml`:
```yaml
server: "<forwarder host>:7071"      # was: the server address
server_public_key: "..."             # unchanged — the REAL server's public key
private_key: "..."                   # unchanged
```

Restart the agents; they will connect through the forwarder to the server as usual.

## Installation
Every [release](https://github.com/gyptazy/monrustic-zone-forwarder/releases) provides packages for x86_64 and aarch64, and a tarball with the binary. The Linux binaries need glibc 2.28 or newer: Debian 10+, Ubuntu 20.04+, RHEL / Rocky / AlmaLinux 8+.

### Debian Repository
The official Monrustic Debian packages are shipped via the [gyptazy.com](https://gyptazy.com) open-source solutions repository. You can add the repository and install the packages by running the following commands:

```sh
# Add the official gyptazy.com repository
curl https://git.gyptazy.com/api/packages/gyptazy/debian/repository.key -o /etc/apt/keyrings/gyptazy.asc
echo "deb [signed-by=/etc/apt/keyrings/gyptazy.asc] https://packages.gyptazy.com/api/packages/gyptazy/debian trixie main" | sudo tee -a /etc/apt/sources.list.d/gyptazy.list
apt-get update

# Install Monrustic zone forwarder
apt-get install -y monrustic-zone-forwarder
```

### Debian Package
```sh
wget https://github.com/gyptazy/monrustic-zone-forwarder/releases/download/v<VERSION>/monrustic-zone-forwarder_<VERSION>-1_amd64.deb
apt-get -y install ./monrustic-zone-forwarder_<VERSION>-1_amd64.deb
```

### RedHat Package
```sh
wget https://github.com/gyptazy/monrustic-zone-forwarder/releases/download/v<VERSION>/monrustic-zone-forwarder-<VERSION>-1.x86_64.rpm
dnf install ./monrustic-zone-forwarder-<VERSION>-1.x86_64.rpm
systemctl enable --now monrustic-zone-forwarder
```

### Manual Installation
When running the zone forwarder on a system that is not officially supported and packaged, grab the generic `monrustic-zone-forwarder-<VERSION>-x86_64-linux.tar.gz` archive and run the following commands:

```sh
wget https://github.com/gyptazy/monrustic-zone-forwarder/releases/download/v<VERSION>/monrustic-zone-forwarder-<VERSION>-x86_64-linux.tar.gz
tar xfvz monrustic-zone-forwarder-<VERSION>-x86_64-linux.tar.gz
cd monrustic-zone-forwarder-<VERSION>
useradd --system --home-dir /nonexistent --no-create-home --shell /usr/sbin/nologin monrustic-zone-forwarder
install -d /etc/monrustic
install -m 0755 monrustic-zone-forwarder /opt/monrustic/bin/
install -m 0640 -g monrustic-zone-forwarder config/forwarder.yaml /etc/monrustic/forwarder.yaml
install -m 0644 deploy/monrustic-zone-forwarder.service /etc/systemd/system/
systemctl daemon-reload && systemctl enable --now monrustic-zone-forwarder
```

### Container Image
The official Monrustic zone forwarder container image is available for amd64 and arm64 at the following registry:

```
packages.gyptazy.com/gyptazy/monrustic-zone-forwarder:latest
```

### From Source
```sh
cargo build --release
```

The binary is `target/release/monrustic-zone-forwarder`. After building, follow the instructions from the manual installation chapter. Packages are built with [cargo-deb](https://github.com/kornelski/cargo-deb) and [cargo-generate-rpm](https://github.com/cat-in-136/cargo-generate-rpm) (`cargo deb`, `cargo generate-rpm`).

### Package Contents
The following files are shipped by the Monrustic zone forwarder packages, which also create the user `monrustic-zone-forwarder`:

| Path | Content |
|---|---|
| `/usr/bin/monrustic-zone-forwarder` | the forwarder |
| `/etc/monrustic/forwarder.yaml` | configuration (`root:monrustic-zone-forwarder`, mode 0640; kept on upgrades) |
| `/usr/lib/systemd/system/monrustic-zone-forwarder.service` | systemd unit |

## Ports & Firewalling
The zone forwarder listens for agent connections and connects out to the upstream Monrustic server. It opens no other ports.

Incoming connections to the zone forwarder:

| Port | Protocol | Direction | Used by | Purpose |
|------|----------|-----------|---------|---------|
| 7071 | TCP (Noise protocol) | Inbound | Monrustic agents in the zone | Agent connections, relayed to the server |

Outgoing connections from the zone forwarder:

| Port | Protocol | Direction | Destination | Purpose |
|------|----------|-----------|-------------|---------|
| 7071 | TCP (Noise protocol) | Outbound | Monrustic server | Forwarded agent connections |

The listen port is set with `listen:` in `forwarder.yaml` and the upstream address with `upstream:`. Both listen on IPv4 and IPv6 by default; IPv6 sockets are set to v6-only so both entries can share the same port.

Typical firewall rules for microsegmentation:

* **Zone agents → zone forwarder**: allow TCP port 7071 outbound from the zone, inbound to the forwarder.
* **Zone forwarder → Monrustic server**: allow TCP port 7071 outbound from the forwarder to the server.
* **Zone agents → Monrustic server directly**: block (this is the point of the forwarder).

## Documentation
### Configuration
The configuration file is `/etc/monrustic/forwarder.yaml`. See [`config/forwarder.yaml`](config/forwarder.yaml) for all options with descriptions.

| Option | Default | Description |
|--------|---------|-------------|
| `listen` | `["0.0.0.0:7071", "[::]:7071"]` | Addresses to listen on for incoming agent connections |
| `upstream` | *(required)* | The Monrustic server to forward connections to: `"host:port"` |
| `allowed_sources` | `[]` (allow all) | Restrict which source CIDRs may connect (see below) |
| `max_connections` | `1024` | Maximum concurrent forwarded connections |
| `logging.level` | `info` | Log level: `error`, `warn`, `info`, `debug` or `trace` |

The `RUST_LOG` environment variable overrides `logging.level` and supports per-module filters.

### Access Control
The `allowed_sources` list restricts which source IPs may connect to the forwarder. Connections from addresses not covered by any listed CIDR are dropped before the relay is opened. An empty list (the default) allows connections from any source.

```yaml
allowed_sources:
  - "10.42.0.0/16"
  - "192.168.5.0/24"
```

This is an optional defence-in-depth measure; the Monrustic server always authenticates agents by their Noise public key regardless of where the connection originates.

## Docs
More information and details can be found in the official Monrustic docs at: [monrustic.net/docs](https://monrustic.net/docs).

## License
AGPL-3.0, see [LICENSE](LICENSE).

## Community & Support
Have questions, ideas, or need help with Monrustic?  
There are multiple ways to get support and connect with the community.

[Join the Monrustic Discord server](https://discord.gg/p9UxdMnx) for real-time discussions, help, and exchange with other users.

If you found a bug, want to request a feature, or suggest an improvement, please [create](https://github.com/gyptazy/monrustic-zone-forwarder/issues) an issue on GitHub. Your feedback is invaluable in making Monrustic better for everyone!

## Author
* [Florian Paul Azim Hoberg (gyptazy)](https://gyptazy.com/monrustic/)
* [monrustic.net](https://monrustic.net)
