---
title: "CBPeripheralManagerState"
path: /documentation/corebluetooth/cbperipheralmanagerstate
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanagerstate
kind: enum
module: Core Bluetooth
platforms: "iOS 6.0+ (deprecated 10.0), iPadOS 6.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.13), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 3.0)"
---

# CBPeripheralManagerState

*Enumeration*

Values that represent the current state of the peripheral manager.

**Availability:** iOS 6.0+ (deprecated 10.0), iPadOS 6.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.13), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 3.0)

```swift
enum CBPeripheralManagerState
```

## Topics

### Constants

- [`CBPeripheralManagerState.unknown`](cbperipheralmanagerstate/unknown.md) — A manager state that indicates the current state of the peripheral manager is unknown. *(deprecated)*
- [`CBPeripheralManagerState.resetting`](cbperipheralmanagerstate/resetting.md) — A manager state that indicates the connection with the system service was momentarily lost. *(deprecated)*
- [`CBPeripheralManagerState.unsupported`](cbperipheralmanagerstate/unsupported.md) — A manager state that indicates the platform doesn’t support the Bluetooth low energy peripheral/server role. *(deprecated)*
- [`CBPeripheralManagerState.unauthorized`](cbperipheralmanagerstate/unauthorized.md) — A manager state that indicates the app isn’t authorized to use the Bluetooth low energy peripheral/server role. *(deprecated)*
- [`CBPeripheralManagerState.poweredOff`](cbperipheralmanagerstate/poweredoff.md) — A manager state that indicates Bluetooth is currently powered off. *(deprecated)*
- [`CBPeripheralManagerState.poweredOn`](cbperipheralmanagerstate/poweredon.md) — A manager state that indicates Bluetooth is currently powered on and is available to use. *(deprecated)*

### Initializers

- [`init(rawValue:)`](cbperipheralmanagerstate/init(rawvalue_)~856649.md) *(deprecated)*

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

- [`CBCentralManagerState`](cbcentralmanagerstate.md) — Values that represent the current state of a central manager object. *(deprecated)*
- [Deprecated Constants](deprecated-constants.md) — This document describes the constants found in the Core Bluetooth framework.
