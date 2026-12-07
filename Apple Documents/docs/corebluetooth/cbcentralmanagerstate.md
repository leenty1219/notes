---
title: "CBCentralManagerState"
path: /documentation/corebluetooth/cbcentralmanagerstate
url: https://developer.apple.com/documentation/corebluetooth/cbcentralmanagerstate
kind: enum
module: Core Bluetooth
platforms: "iOS 5.0+ (deprecated 10.0), iPadOS 5.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.13), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 3.0)"
---

# CBCentralManagerState

*Enumeration*

Values that represent the current state of a central manager object.

**Availability:** iOS 5.0+ (deprecated 10.0), iPadOS 5.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.13), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 3.0)

```swift
enum CBCentralManagerState
```

## Topics

### Constants

- [`CBCentralManagerState.poweredOff`](cbcentralmanagerstate/poweredoff.md) — A state that indicates Bluetooth is currently powered off. *(deprecated)*
- [`CBCentralManagerState.poweredOn`](cbcentralmanagerstate/poweredon.md) — A state that indicates Bluetooth is currently powered on and available to use. *(deprecated)*
- [`CBCentralManagerState.resetting`](cbcentralmanagerstate/resetting.md) — A state that indicates the connection with the system service was momentarily lost. *(deprecated)*
- [`CBCentralManagerState.unauthorized`](cbcentralmanagerstate/unauthorized.md) — A state that indicates the application isn’t authorized to use the Bluetooth low energy role. *(deprecated)*
- [`CBCentralManagerState.unknown`](cbcentralmanagerstate/unknown.md) — The manager’s state is unknown. *(deprecated)*
- [`CBCentralManagerState.unsupported`](cbcentralmanagerstate/unsupported.md) — A state that indicates this device doesn’t support the Bluetooth low energy central or client role. *(deprecated)*

### Initializers

- [`init(rawValue:)`](cbcentralmanagerstate/init(rawvalue_)~856649.md) *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Deprecated

- [`CBPeripheralManagerState`](cbperipheralmanagerstate.md) — Values that represent the current state of the peripheral manager. *(deprecated)*
- [Deprecated Constants](deprecated-constants.md) — This document describes the constants found in the Core Bluetooth framework.
