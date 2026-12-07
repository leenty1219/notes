---
title: "CBPeripheralManagerAuthorizationStatus.restricted"
path: /documentation/corebluetooth/cbperipheralmanagerauthorizationstatus/restricted
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanagerauthorizationstatus/restricted
kind: case
module: Core Bluetooth
platforms: "iOS 7.0+ (deprecated 13.0), iPadOS 7.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.15), tvOS 9.0+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 6.0)"
---

# CBPeripheralManagerAuthorizationStatus.restricted

*Case*

An authorization status that indicates this app isn’t authorized to share data using Bluetooth while in the background.

**Availability:** iOS 7.0+ (deprecated 13.0), iPadOS 7.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.15), tvOS 9.0+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 6.0)

```swift
case restricted
```

## Discussion

The user can’t change this app’s status, possibly due to active restrictions such as parental controls being in place.

## See Also

### Constants

- [`CBPeripheralManagerAuthorizationStatus.notDetermined`](notdetermined.md) — An authorization status that indicates the user hasn’t indicated whether this app can share data using Bluetooth while in the background. *(deprecated)*
- [`CBPeripheralManagerAuthorizationStatus.denied`](denied.md) — An authorization status that indicates the user explicitly denied this app from sharing data using Bluetooth while in the background. *(deprecated)*
- [`CBPeripheralManagerAuthorizationStatus.authorized`](authorized.md) — An authorization status that indicates the user authorized this app to share data using Bluetooth while in the background. *(deprecated)*
