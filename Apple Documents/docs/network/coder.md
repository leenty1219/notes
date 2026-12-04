---
title: "Coder"
path: /documentation/network/coder
url: https://developer.apple.com/documentation/network/coder
kind: struct
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# Coder

*Structure*

A protocol that frames and encodes/decodes Codable types.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct Coder<Sending, Receiving, CoderType> where Sending : Encodable, Receiving : Decodable, CoderType : NetworkCoder
```

## Overview

Supports sending and receiving Codable types using a specified format.

## Topics

### Initializers

- [`init(_:using:_:)`](coder/init(__using___)-61vdl~b5c003.md) — Create a Coder protocol.
- [`init(_:using:_:)`](coder/init(__using___)-8o8kw~66cd55.md) — Create a Coder protocol.
- [`init(receiving:sending:using:_:)`](coder/init(receiving_sending_using___)-4mm04~bb0909.md) — Create a Coder protocol.
- [`init(receiving:sending:using:_:)`](coder/init(receiving_sending_using___)-7d2qd~b14f04.md) — Create a Coder protocol
- [`init(sending:receiving:using:_:)`](coder/init(sending_receiving_using___)-1579q~068028.md) — Create a Coder protocol
- [`init(sending:receiving:using:_:)`](coder/init(sending_receiving_using___)-7ox25~9e2a61.md) — Create a Coder protocol.

## Relationships

### Conforms To

- [`MessageProtocol`](messageprotocol.md) — Types that conform to MessageProtocol send and receive messages. The conforming type is responsible for specifying its message-specific metadata.
- [`NetworkProtocolOptions`](networkprotocoloptions.md)
- [`OneToOneProtocol`](onetooneprotocol.md) — Types that conform to OneToOneProtocol are allowed to be the top protocol in a network protocol stack for non-multiplexed connections.
