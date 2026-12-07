---
title: "NetworkChannel.State"
path: /documentation/network/networkchannel/state-swift.enum
url: https://developer.apple.com/documentation/network/networkchannel/state-swift.enum
kind: enum
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# NetworkChannel.State

*Enumeration*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
enum State
```

## Topics

### Enumeration Cases

- [`NetworkChannel.State.cancelled`](state-swift.enum/cancelled.md) — Cancelled connections have been invalidated by the client and will send no more events
- [`NetworkChannel.State.failed(_:)`](state-swift.enum/failed(__)~b84328.md)
- [`NetworkChannel.State.preparing`](state-swift.enum/preparing.md) — Preparing connections are actively establishing the connection
- [`NetworkChannel.State.ready`](state-swift.enum/ready.md) — Ready connections can send and receive data
- [`NetworkChannel.State.setup`](state-swift.enum/setup.md) — The initial state prior to start
- [`NetworkChannel.State.waiting(_:)`](state-swift.enum/waiting(__)~ac7549.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
