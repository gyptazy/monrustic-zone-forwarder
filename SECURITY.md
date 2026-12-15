# Security Policy

## Reporting a Vulnerability

If you discover a security vulnerability in Monrustic Zone Forwarder, please **do not open a public GitHub issue**. Instead, report it privately so we can address it before public disclosure.

**Report via GitHub private advisory:**
[https://github.com/gyptazy/monrustic-zone-forwarder/security/advisories/new](https://github.com/gyptazy/monrustic-zone-forwarder/security/advisories/new)

Alternatively, you can reach the maintainer by email at the address listed on [https://monrustic.net](https://monrustic.net).

Please include in your report:
- A description of the vulnerability and its potential impact
- Steps to reproduce or a proof-of-concept
- Affected versions
- Any suggested mitigations, if you have them

We aim to acknowledge reports within **3 business days** and to provide a fix or mitigation plan within **14 days** for confirmed issues, depending on severity and complexity.

We kindly ask that you give us a reasonable time to address the issue before any public disclosure (coordinated disclosure).

---

## Supported Versions

Only the latest release receives security fixes. We encourage everyone to run the most recent version.

| Version | Supported |
|---------|-----------|
| Latest  | Yes       |
| Older   | No        |

---

## Security Design

### Transparent TCP Relay

The zone forwarder is a pure TCP relay: it accepts connections from Monrustic agents and forwards the raw bytes to the upstream Monrustic server. It does not inspect, modify, or terminate the application-layer stream.

The **Noise protocol** handshake (`Noise_IK_25519_ChaChaPoly_BLAKE2s`) is completed **end-to-end between the agent and the server**. Because the forwarder never holds any Noise key material, it cannot decrypt or tamper with agent traffic. No monitoring data or credentials are accessible to the forwarder process.

### No Credential Exposure

The forwarder holds no secrets: its configuration contains only the upstream server address, listen addresses, and optional IP allowlist. Agent private keys and the server private key never pass through the forwarder in a form it can read.

### Access Control

The `allowed_sources` option restricts which source CIDRs may connect to the forwarder. Connections from addresses outside the allowlist are dropped before any data is forwarded. This is a defence-in-depth measure: the Monrustic server independently authenticates every agent by its Noise public key regardless of where the connection originates.

### Principle of Least Privilege

The forwarder process does not require root privileges. The provided systemd unit and FreeBSD rc.d script run as a dedicated `monrustic-zone-forwarder` user. The configuration file is readable only by that user and root (mode 0640).

---

## Hardening Recommendations

- **Use `allowed_sources`** to restrict connections to the CIDR ranges of agent hosts in the zone. This limits blast radius if the forwarder host is compromised.
- **Firewall both sides:** allow inbound TCP 7071 only from agent hosts, and outbound TCP 7071 only to the Monrustic server. Block direct agent-to-server connections at the zone boundary.
- **Restrict the config file:** `chmod 640 /etc/monrustic/forwarder.yaml` owned by `root:monrustic-zone-forwarder` (this is the default from the packages).
- **Keep Monrustic Zone Forwarder up to date.** Only the latest release receives security fixes.
