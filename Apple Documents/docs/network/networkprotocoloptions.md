---
title: "NetworkProtocolOptions"
path: /documentation/network/networkprotocoloptions
url: https://developer.apple.com/documentation/network/networkprotocoloptions
kind: protocol
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# NetworkProtocolOptions

*Protocol*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
protocol NetworkProtocolOptions
```

## Topics

### Associated Types

- [`BelowProtocol`](networkprotocoloptions/belowprotocol.md)
- [`Metadata`](networkprotocoloptions/metadata.md)
- [`ProtocolStorage`](networkprotocoloptions/protocolstorage.md)

### Type Aliases

- [`NetworkProtocolOptions.Message`](networkprotocoloptions/message.md)

## Relationships

### Inherited By

- [`DatagramProtocol`](datagramprotocol.md) — Types that conform to DatagramProtocol send and receive messages with minimal or no metadata, usually constrained to a fixed maximum size.
- [`MessageProtocol`](messageprotocol.md) — Types that conform to MessageProtocol send and receive messages. The conforming type is responsible for specifying its message-specific metadata.
- [`MultiplexProtocol`](multiplexprotocol.md) — Types that conform to MultiplexProtocol are allowed to be the top protocol in a network protocol stack for multiplexing network connection objects.
- [`OneToOneProtocol`](onetooneprotocol.md) — Types that conform to OneToOneProtocol are allowed to be the top protocol in a network protocol stack for non-multiplexed connections.
- [`StreamProtocol`](streamprotocol.md) — Types that conform to the StreamProtocol protocol expose methods for sending and receiving byte streams.

### Conforming Types

- [`Coder`](coder.md) — A protocol that frames and encodes/decodes Codable types.
- [`DTLS`](dtls.md) — The system definition of the Datagram Transport Layer Security (DTLS) protocol.
- [`Framer`](framer.md) — An instance of a Framer protocol to load into a protocol stack.
- [`IP`](ip.md) — The system definition of the Internet Protocol (IP).
- [`QUIC`](quic.md) — The system definition of the QUIC protocol.
- [`QUICDatagram`](quicdatagram.md) — Send and receive unreliable datagrams over QUIC via RFC 9221
- [`QUICStream`](quicstream.md) — A QUIC stream that runs over a QUIC connection.
- [`TCP`](tcp.md) — The system definition of the Transmission Control Protocol (TCP).
- [`TLS`](tls.md) — The system definition of the Transport Layer Security (TLS) protocol.
- [`TLV`](tlv.md) — A Type-Length-Value (TLV) framing protocol.
- [`UDP`](udp.md) — The system definition of the User Datagram Protocol (UDP).
- [`WebSocket`](websocket.md) — The system definition of the WebSocket protocol.
