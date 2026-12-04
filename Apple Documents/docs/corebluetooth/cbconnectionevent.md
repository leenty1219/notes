---
title: "CBConnectionEvent"
path: /documentation/corebluetooth/cbconnectionevent
url: https://developer.apple.com/documentation/corebluetooth/cbconnectionevent
kind: enum
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CBConnectionEvent

*Enumeration*

A change to the connection state of a peer.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
enum CBConnectionEvent
```

## Topics

### Events

- [`CBConnectionEvent.peerConnected`](cbconnectionevent/peerconnected.md) — The peer has connected to the local device.
- [`CBConnectionEvent.peerDisconnected`](cbconnectionevent/peerdisconnected.md) — The peer has disconnected from the local device.

### Initializers

- [`init(rawValue:)`](cbconnectionevent/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Receiving Connection Events

- [`registerForConnectionEvents(options:)`](cbcentralmanager/registerforconnectionevents(options_)~978246.md) — Register for an event notification when the central manager makes a connection matching the given options.
- [Peripheral Connection Options](peripheral-connection-options.md) — Keys used to pass options when connecting to a peripheral.
- [`CBConnectionEventMatchingOption`](cbconnectioneventmatchingoption.md) — A set of options to use when registering for connection events.
