---
title: "CBManagerState"
path: /documentation/corebluetooth/cbmanagerstate
url: https://developer.apple.com/documentation/corebluetooth/cbmanagerstate
kind: enum
module: Core Bluetooth
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# CBManagerState

*Enumeration*

The possible states of a Core Bluetooth manager.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
enum CBManagerState
```

## Topics

### Manager States

- [`CBManagerState.poweredOff`](cbmanagerstate/poweredoff.md) — A state that indicates Bluetooth is currently powered off.
- [`CBManagerState.poweredOn`](cbmanagerstate/poweredon.md) — A state that indicates Bluetooth is currently powered on and available to use.
- [`CBManagerState.resetting`](cbmanagerstate/resetting.md) — A state that indicates the connection with the system service was momentarily lost.
- [`CBManagerState.unauthorized`](cbmanagerstate/unauthorized.md) — A state that indicates the application isn’t authorized to use the Bluetooth low energy role.
- [`CBManagerState.unknown`](cbmanagerstate/unknown.md) — The manager’s state is unknown.
- [`CBManagerState.unsupported`](cbmanagerstate/unsupported.md) — A state that indicates this device doesn’t support the Bluetooth low energy central or client role.

### Initializers

- [`init(rawValue:)`](cbmanagerstate/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing the Manager’s Properties

- [`state`](cbmanager/state.md) — The current state of the manager.
