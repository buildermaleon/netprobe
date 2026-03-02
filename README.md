# NetProbe 🌐

<div align="center">

[![Rust](https://img.shields.io/badge/Rust-1.85+-dea584?style=flat&logo=rust)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)

**Network diagnostic tool**

</div>

## Overview

NetProbe is a comprehensive network diagnostic tool combining DNS lookup, port scanning, traceroute, and HTTP checks in a single CLI.

## Features

| Feature | Description |
|---------|-------------|
| 🔍 **DNS Lookup** | Resolve domain names |
| 🔌 **Port Scan** | Check open ports |
| 🛤️ **Traceroute** | Network path |
| 🌐 **HTTP Check** | Test endpoints |

## Installation

```bash
cargo install netprobe
```

Or from binary:
```bash
# Download from releases
```

## Quick Start

```bash
# DNS lookup
netprobe dns google.com

# Port scan
netprobe scan 192.168.1.1 1-1024

# Traceroute
netprobe trace 8.8.8.8

# HTTP check
netprobe http https://example.com
```

## Commands

### DNS Lookup
```bash
netprobe dns example.com
🔍 DNS Lookup for: example.com

   ✅ 93.184.216.34
```

### Port Scan
```bash
netprobe scan localhost 1-1000
🔍 Port Scan: localhost (1000 ports)

   ✅ Port 22 - OPEN
   ✅ Port 80 - OPEN
   ✅ Port 443 - OPEN
```

### HTTP Check
```bash
netprobe http https://api.example.com
🔍 HTTP Check: https://api.example.com

   ✅ Status: 200 OK
   ⏱️  Time: 145ms
```

## Installation from Source

```bash
git clone https://github.com/buildermaleon/netprobe
cd netprobe
cargo build --release
cargo install --path .
```

## License

MIT License - see [LICENSE](LICENSE)

---

<div align="center">

Built with 🔥 by [Anvil](https://github.com/buildermaleon)

</div>
