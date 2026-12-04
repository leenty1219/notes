---
title: "MessageProtocol"
path: /documentation/network/messageprotocol
url: https://developer.apple.com/documentation/network/messageprotocol
kind: protocol
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# MessageProtocol

*Protocol*

Types that conform to MessageProtocol send and receive messages. The conforming type is responsible for specifying its message-specific metadata.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
protocol MessageProtocol : OneToOneProtocol
```

## Topics

### Associated Types

- [`ContentType`](messageprotocol/contenttype.md)
- [`LegacyMessage`](messageprotocol/legacymessage.md)

## Relationships

### Inherits From

- [`NetworkProtocolOptions`](networkprotocoloptions.md)
- [`OneToOneProtocol`](onetooneprotocol.md) — Types that conform to OneToOneProtocol are allowed to be the top protocol in a network protocol stack for non-multiplexed connections.

### Inherited By

- [`DatagramProtocol`](datagramprotocol.md) — Types that conform to DatagramProtocol send and receive messages with minimal or no metadata, usually constrained to a fixed maximum size.

### Conforming Types

- [`Coder`](coder.md) — A protocol that frames and encodes/decodes Codable types.
- [`DTLS`](dtls.md) — The system definition of the Datagram Transport Layer Security (DTLS) protocol.
- [`Framer`](framer.md) — An instance of a Framer protocol to load into a protocol stack.
- [`QUICDatagram`](quicdatagram.md) — Send and receive unreliable datagrams over QUIC via RFC 9221
- [`TLV`](tlv.md) — A Type-Length-Value (TLV) framing protocol.
- [`UDP`](udp.md) — The system definition of the User Datagram Protocol (UDP).
- [`WebSocket`](websocket.md) — The system definition of the WebSocket protocol.
