---
title: "authorized"
path: /documentation/corelocation/clauthorizationstatus/authorized
url: https://developer.apple.com/documentation/corelocation/clauthorizationstatus/authorized
kind: property
module: Core Location
platforms: "iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.6+"
---

# authorized

*Type Property*

The user authorized the app to use location services.

**Availability:** iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.6+

```swift
static var authorized: CLAuthorizationStatus { get }
```

## See Also

### Getting the authorization status

- [`CLAuthorizationStatus.notDetermined`](notdetermined.md) — The user has not chosen whether the app can use location services.
- [`CLAuthorizationStatus.restricted`](restricted.md) — The app is not authorized to use location services.
- [`CLAuthorizationStatus.denied`](denied.md) — The user denied the use of location services for the app or they are disabled globally in Settings.
- [`CLAuthorizationStatus.authorizedAlways`](authorizedalways.md) — The user authorized the app to start location services at any time.
- [`CLAuthorizationStatus.authorizedWhenInUse`](authorizedwheninuse.md) — The user authorized the app to start location services while it is in use.
