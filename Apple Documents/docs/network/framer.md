---
title: "Framer"
path: /documentation/network/framer
url: https://developer.apple.com/documentation/network/framer
kind: struct
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# Framer

*Structure*

An instance of a Framer protocol to load into a protocol stack.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct Framer<T> where T : FramerProtocol
```

## Topics

### Initializers

- [`init(_:)`](framer/init(__)-4jsj5~ca8f1f.md) — Create a Framer protocol for use in a protocol stack.
- [`init(_:)`](framer/init(__)-7946z~9191fa.md) — Create a Framer protocol for use in a protocol stack.
- [`init(using:_:)`](framer/init(using___)-16qam~eb5b8f.md) — Create a Framer protocol for use in a protocol stack.
- [`init(using:_:)`](framer/init(using___)-94t7p~acf813.md) — Create a Framer protocol for use in a protocol stack.

### Instance Properties

- [`options`](framer/options.md) — The framer options to use with this framer.

## Relationships

### Conforms To

- [`MessageProtocol`](messageprotocol.md) — Types that conform to MessageProtocol send and receive messages. The conforming type is responsible for specifying its message-specific metadata.
- [`NetworkProtocolOptions`](networkprotocoloptions.md)
- [`OneToOneProtocol`](onetooneprotocol.md) — Types that conform to OneToOneProtocol are allowed to be the top protocol in a network protocol stack for non-multiplexed connections.
