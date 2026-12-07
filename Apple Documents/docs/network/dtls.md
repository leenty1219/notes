---
title: "DTLS"
path: /documentation/network/dtls
url: https://developer.apple.com/documentation/network/dtls
kind: struct
module: Network
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# DTLS

*Structure*

The system definition of the Datagram Transport Layer Security (DTLS) protocol.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct DTLS
```

## Overview

Supports sending and receiving encrypted byte datagrams.

## Topics

### Initializers

- [`init()`](dtls/init().md) — Create a DTLS protocol to use in a protocol stack.
- [`init(_:)`](dtls/init(__)~00a2b9.md) — Create a DTLS protocol to use in a protocol stack.

### Instance Methods

- [`applicationProtocols(_:)`](dtls/applicationprotocols(__)~4b21a1.md) — Set application protocols supported by clients of this protocol.
- [`certificateValidator(_:)`](dtls/certificatevalidator(__)~0f6e62.md) — Set a closure to provide custom verification of the peer’s credentials during the DTLS handshake.
- [`cipherSuiteGroups(_:)`](dtls/ciphersuitegroups(__)~80824b.md) — Set DTLS ciphersuite groups to the set of enabled ciphersuites.
- [`cipherSuites(_:)`](dtls/ciphersuites(__)~a5cd9b.md) — Set DTLS ciphersuites to the set of enabled ciphersuites.
- [`earlyDataEnabled(_:)`](dtls/earlydataenabled(__)~1e13e2.md) — Enable early data (0-RTT) for DTLS.
- [`localIdentity(_:)`](dtls/localidentity(__)~9fe136.md) — Set the local identity DTLS uses during the handshake.
- [`peerAuthentication(_:)`](dtls/peerauthentication(__)~bbf2f3.md) — Specify a preference for how to authenticate the peer.
- [`ticketsEnabled(_:)`](dtls/ticketsenabled(__)~3d982a.md) — Enable DTLS session ticket support.
- [`version(min:max:)`](dtls/version(min_max_)~4e3e3a.md)

### Enumerations

- [`DTLS.PeerAuthentication`](dtls/peerauthentication.md) — PeerAuthentication specifies how to authenticate the peer end of the connection.

## Relationships

### Conforms To

- [`DatagramProtocol`](datagramprotocol.md) — Types that conform to DatagramProtocol send and receive messages with minimal or no metadata, usually constrained to a fixed maximum size.
- [`MessageProtocol`](messageprotocol.md) — Types that conform to MessageProtocol send and receive messages. The conforming type is responsible for specifying its message-specific metadata.
- [`NetworkProtocolOptions`](networkprotocoloptions.md)
- [`OneToOneProtocol`](onetooneprotocol.md) — Types that conform to OneToOneProtocol are allowed to be the top protocol in a network protocol stack for non-multiplexed connections.
