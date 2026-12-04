---
title: "DatagramProtocol"
path: /documentation/network/datagramprotocol
url: https://developer.apple.com/documentation/network/datagramprotocol
kind: protocol
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# DatagramProtocol

*Protocol*

Types that conform to DatagramProtocol send and receive messages with minimal or no metadata, usually constrained to a fixed maximum size.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
protocol DatagramProtocol : MessageProtocol
```

## Relationships

### Inherits From

- [`MessageProtocol`](messageprotocol.md) — Types that conform to MessageProtocol send and receive messages. The conforming type is responsible for specifying its message-specific metadata.
- [`NetworkProtocolOptions`](networkprotocoloptions.md)
- [`OneToOneProtocol`](onetooneprotocol.md) — Types that conform to OneToOneProtocol are allowed to be the top protocol in a network protocol stack for non-multiplexed connections.

### Conforming Types

- [`DTLS`](dtls.md) — The system definition of the Datagram Transport Layer Security (DTLS) protocol.
- [`QUICDatagram`](quicdatagram.md) — Send and receive unreliable datagrams over QUIC via RFC 9221
- [`UDP`](udp.md) — The system definition of the User Datagram Protocol (UDP).
