---
title: "CLAuthorizationStatus.denied"
path: /documentation/corelocation/clauthorizationstatus/denied
url: https://developer.apple.com/documentation/corelocation/clauthorizationstatus/denied
kind: case
module: Core Location
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CLAuthorizationStatus.denied

*Case*

The user denied the use of location services for the app or they are disabled globally in Settings.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case denied
```

## Discussion

When the authorization status is denied, your app can’t use location services. The status can be denied when:

- The user denied location permissions for your app.
- The user turned off location services for the device in Settings.
- Location services are unavailable because the device is in Airplane mode.

If the user re-enables location services in Settings, your app’s authorization returns to its previous state. The status change is reported to your delegate’s [`locationManager(_:didChangeAuthorization:)`](../cllocationmanagerdelegate/locationmanager(__didchangeauthorization_)~540dbe.md) method.

You may call [`locationServicesEnabled()`](../cllocationmanager/locationservicesenabled().md) if you wish to determine whether location services are available globally on the device.

## See Also

### Getting the authorization status

- [`CLAuthorizationStatus.notDetermined`](notdetermined.md) — The user has not chosen whether the app can use location services.
- [`CLAuthorizationStatus.restricted`](restricted.md) — The app is not authorized to use location services.
- [`authorized`](authorized.md) — The user authorized the app to use location services. *(deprecated)*
- [`CLAuthorizationStatus.authorizedAlways`](authorizedalways.md) — The user authorized the app to start location services at any time.
- [`CLAuthorizationStatus.authorizedWhenInUse`](authorizedwheninuse.md) — The user authorized the app to start location services while it is in use.
