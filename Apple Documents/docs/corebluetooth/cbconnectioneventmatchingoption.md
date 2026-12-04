---
title: "CBConnectionEventMatchingOption"
path: /documentation/corebluetooth/cbconnectioneventmatchingoption
url: https://developer.apple.com/documentation/corebluetooth/cbconnectioneventmatchingoption
kind: struct
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CBConnectionEventMatchingOption

*Structure*

A set of options to use when registering for connection events.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
struct CBConnectionEventMatchingOption
```

## Topics

### Creating a Matching Option Instance

- [`init(rawValue:)`](cbconnectioneventmatchingoption/init(rawvalue_)~856649.md) — Creates a matching option from the provided raw value.

### Matching Options

- [`peripheralUUIDs`](cbconnectioneventmatchingoption/peripheraluuids.md) — An array of UUID objects that represents peripherals to match.
- [`serviceUUIDs`](cbconnectioneventmatchingoption/serviceuuids.md) — An array that represents service identifiers to match.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Receiving Connection Events

- [`registerForConnectionEvents(options:)`](cbcentralmanager/registerforconnectionevents(options_)~978246.md) — Register for an event notification when the central manager makes a connection matching the given options.
- [Peripheral Connection Options](peripheral-connection-options.md) — Keys used to pass options when connecting to a peripheral.
- [`CBConnectionEvent`](cbconnectionevent.md) — A change to the connection state of a peer.
