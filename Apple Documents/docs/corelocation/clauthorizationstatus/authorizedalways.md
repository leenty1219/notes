---
title: "CLAuthorizationStatus.authorizedAlways"
path: /documentation/corelocation/clauthorizationstatus/authorizedalways
url: https://developer.apple.com/documentation/corelocation/clauthorizationstatus/authorizedalways
kind: case
module: Core Location
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 9.0+, watchOS 2.0+"
---

# CLAuthorizationStatus.authorizedAlways

*Case*

The user authorized the app to start location services at any time.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 9.0+, watchOS 2.0+

```swift
case authorizedAlways
```

## Discussion

This authorization allows you to use all location services and receive location events whether or not your app is in use.

## See Also

### Getting the authorization status

- [`CLAuthorizationStatus.notDetermined`](notdetermined.md) — The user has not chosen whether the app can use location services.
- [`CLAuthorizationStatus.restricted`](restricted.md) — The app is not authorized to use location services.
- [`CLAuthorizationStatus.denied`](denied.md) — The user denied the use of location services for the app or they are disabled globally in Settings.
- [`authorized`](authorized.md) — The user authorized the app to use location services. *(deprecated)*
- [`CLAuthorizationStatus.authorizedWhenInUse`](authorizedwheninuse.md) — The user authorized the app to start location services while it is in use.
