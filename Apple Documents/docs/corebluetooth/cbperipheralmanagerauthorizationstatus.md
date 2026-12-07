---
title: "CBPeripheralManagerAuthorizationStatus"
path: /documentation/corebluetooth/cbperipheralmanagerauthorizationstatus
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanagerauthorizationstatus
kind: enum
module: Core Bluetooth
platforms: "iOS 7.0+ (deprecated 13.0), iPadOS 7.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.15), tvOS 9.0+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 6.0)"
---

# CBPeripheralManagerAuthorizationStatus

*Enumeration*

Values representing the current authorization state of the peripheral manager.

**Availability:** iOS 7.0+ (deprecated 13.0), iPadOS 7.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.15), tvOS 9.0+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 6.0)

```swift
enum CBPeripheralManagerAuthorizationStatus
```

## Topics

### Constants

- [`CBPeripheralManagerAuthorizationStatus.notDetermined`](cbperipheralmanagerauthorizationstatus/notdetermined.md) — An authorization status that indicates the user hasn’t indicated whether this app can share data using Bluetooth while in the background. *(deprecated)*
- [`CBPeripheralManagerAuthorizationStatus.restricted`](cbperipheralmanagerauthorizationstatus/restricted.md) — An authorization status that indicates this app isn’t authorized to share data using Bluetooth while in the background. *(deprecated)*
- [`CBPeripheralManagerAuthorizationStatus.denied`](cbperipheralmanagerauthorizationstatus/denied.md) — An authorization status that indicates the user explicitly denied this app from sharing data using Bluetooth while in the background. *(deprecated)*
- [`CBPeripheralManagerAuthorizationStatus.authorized`](cbperipheralmanagerauthorizationstatus/authorized.md) — An authorization status that indicates the user authorized this app to share data using Bluetooth while in the background. *(deprecated)*

### Initializers

- [`init(rawValue:)`](cbperipheralmanagerauthorizationstatus/init(rawvalue_)~856649.md) *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Monitoring the State of a Peripheral Manager

- [`authorizationStatus()`](cbperipheralmanager/authorizationstatus().md) — Returns the app’s authorization status for sharing data while in the background. *(deprecated)*
- [`CBPeripheralManagerState`](cbperipheralmanagerstate.md) — Values that represent the current state of the peripheral manager. *(deprecated)*
