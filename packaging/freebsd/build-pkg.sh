#!/bin/sh
# Builds the FreeBSD package of the zone forwarder with pkg-create(8). Run on FreeBSD:
#
#   cargo build --release
#   sh packaging/freebsd/build-pkg.sh [binary] [output directory] [architecture]
#
# The architecture (amd64 or aarch64) is that of the binary, by default the one of this system;
# a binary cross-built for another architecture can be packaged as well. Writes
# monrustic-zone-forwarder-<version>-freebsd<major>-<arch>.pkg for the FreeBSD major version of
# this system; pkg only installs a package on the major version it was built for.
set -eu

cd "$(dirname "$0")/../.."
bin=${1:-target/release/monrustic-zone-forwarder}
out=${2:-dist}
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
major=$(freebsd-version -u | cut -d. -f1)
arch=${3:-$(uname -p)}
etc=/usr/local/etc/monrustic

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
stage=$work/stage

install -d "$stage/usr/local/bin" "$stage$etc" "$stage/usr/local/etc/rc.d" \
    "$stage/usr/local/share/doc/monrustic-zone-forwarder"
install -m 0755 "$bin" "$stage/usr/local/bin/monrustic-zone-forwarder"
install -m 0640 config/forwarder.yaml "$stage$etc/forwarder.yaml.sample"
install -m 0555 deploy/freebsd/monrustic_zone_forwarder "$stage/usr/local/etc/rc.d/monrustic_zone_forwarder"
install -m 0644 README.md "$stage/usr/local/share/doc/monrustic-zone-forwarder/README.md"

{
    echo "bin/monrustic-zone-forwarder"
    # Copied to forwarder.yaml by post-install, like the ports' @sample (which needs the ports tree).
    echo "@(root,monrustic-zone-forwarder,0640) etc/monrustic/forwarder.yaml.sample"
    echo "etc/rc.d/monrustic_zone_forwarder"
    echo "share/doc/monrustic-zone-forwarder/README.md"
} > "$work/plist"

# Upgrades (pkg add / pkg upgrade) run only the install scripts of the new version. Like ports,
# the package does not restart the forwarder (pkg also ends processes its scripts leave behind).
cat > "$work/manifest" <<EOF
name: monrustic-zone-forwarder
version: "$version"
origin: net/monrustic-zone-forwarder
comment: "Monrustic zone forwarder for microsegmented networks"
www: "https://monrustic.net"
maintainer: "gyptazy@gyptazy.com"
prefix: /usr/local
abi: "FreeBSD:$major:$arch"
licenselogic: single
licenses: [AGPLv3]
categories: [net]
desc: <<EOD
Transparent TCP relay for microsegmented networks. Agents in an isolated zone
connect to the forwarder; the forwarder passes connections to the upstream
Monrustic server. The Noise protocol handshake (Curve25519, ChaCha20-Poly1305,
BLAKE2s) is end-to-end between each agent and the server: the forwarder moves
raw bytes and cannot decrypt agent traffic. No key changes are needed on agents
or server.
EOD
scripts: {
  pre-install: <<EOD
if ! pw groupshow monrustic-zone-forwarder >/dev/null 2>&1; then
    pw groupadd monrustic-zone-forwarder
fi
if ! pw usershow monrustic-zone-forwarder >/dev/null 2>&1; then
    pw useradd monrustic-zone-forwarder -g monrustic-zone-forwarder -d /nonexistent -s /usr/sbin/nologin -c "Monrustic zone forwarder"
fi
EOD
  post-install: <<EOD
# The configuration is created from the sample once; an edited one is kept on upgrades.
if [ ! -f $etc/forwarder.yaml ]; then
    cp -p $etc/forwarder.yaml.sample $etc/forwarder.yaml
fi
EOD
  pre-deinstall: <<EOD
service monrustic_zone_forwarder onestop >/dev/null 2>&1 || true
# An unchanged configuration goes with the package; an edited one stays.
if cmp -s $etc/forwarder.yaml $etc/forwarder.yaml.sample; then
    rm -f $etc/forwarder.yaml
fi
EOD
}
messages: [
  { type: install, message: <<EOD
Set the upstream Monrustic server in $etc/forwarder.yaml:

  upstream: "<server>:7071"

Then start the forwarder:

  sysrc monrustic_zone_forwarder_enable=YES
  service monrustic_zone_forwarder start

Point agents in the zone at this host's address instead of the server.
EOD
  },
  { type: upgrade, message: <<EOD
Restart a running forwarder to use the new version:

  service monrustic_zone_forwarder restart
EOD
  }
]
EOF

mkdir -p "$out"
pkg create -M "$work/manifest" -p "$work/plist" -r "$stage" -o "$work"
mv "$work/monrustic-zone-forwarder-$version.pkg" "$out/monrustic-zone-forwarder-$version-freebsd$major-$arch.pkg"
echo "$out/monrustic-zone-forwarder-$version-freebsd$major-$arch.pkg"
