---
title: "authorizationStatus()"
path: /documentation/corebluetooth/cbperipheralmanager/authorizationstatus()
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanager/authorizationstatus()
kind: method
module: Core Bluetooth
platforms: "iOS 7.0+ (deprecated 13.0), iPadOS 7.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.15), tvOS 9.0+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 6.0)"
---

# authorizationStatus()

*Type Method*

Returns the app’s authorization status for sharing data while in the background.

**Availability:** iOS 7.0+ (deprecated 13.0), iPadOS 7.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.15), tvOS 9.0+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 6.0)

```swift
class func authorizationStatus() -> CBPeripheralManagerAuthorizationStatus
```

## Return Value

A value that indicates whether the app has authorization to share data using Bluetooth services while in the background. For a list of possible values, see [`CBPeripheralManagerAuthorizationStatus`](../cbperipheralmanagerauthorizationstatus.md).

## Discussion

The system manages the authorization status of a given app, and considers several factors. The user must explicitly authorize apps to share data using Bluetooth services while in the background state. The system automatically displays a request for user authorization when your app first attempts to use Bluetooth services to share data.

Calling this method doesn’t prompt the user for access. Instead, you use this method to detect restricted access and hide any affected UI features from the user.

## See Also

### Monitoring the State of a Peripheral Manager

- [`CBPeripheralManagerAuthorizationStatus`](../cbperipheralmanagerauthorizationstatus.md) — Values representing the current authorization state of the peripheral manager. *(deprecated)*
- [`CBPeripheralManagerState`](../cbperipheralmanagerstate.md) — Values that represent the current state of the peripheral manager. *(deprecated)*
