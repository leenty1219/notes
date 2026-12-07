---
title: "NetworkListener.State"
path: /documentation/network/networklistener/state
url: https://developer.apple.com/documentation/network/networklistener/state
kind: enum
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# NetworkListener.State

*Enumeration*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
enum State
```

## Topics

### Enumeration Cases

- [`NetworkListener.State.cancelled`](state/cancelled.md) — Cancelled listeners have been invalidated by the client and will send no more events
- [`NetworkListener.State.failed(_:)`](state/failed(__)~b84328.md) — Failed listeners are no longer able to receive incoming connections
- [`NetworkListener.State.ready`](state/ready.md) — Ready listeners are able to receive incoming connections Bonjour service may not yet be registered
- [`NetworkListener.State.setup`](state/setup.md) — Prior to start, the listener will be in the setup state
- [`NetworkListener.State.waiting(_:)`](state/waiting(__)~ac7549.md) — Waiting listeners do not have a viable network

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
