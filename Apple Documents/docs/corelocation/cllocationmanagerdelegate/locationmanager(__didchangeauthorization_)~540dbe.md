---
title: "locationManager(_:didChangeAuthorization:)"
path: /documentation/corelocation/cllocationmanagerdelegate/locationmanager(_:didchangeauthorization:)
url: https://developer.apple.com/documentation/corelocation/cllocationmanagerdelegate/locationmanager(_:didchangeauthorization:)
kind: method
module: Core Location
platforms: "iOS 4.2+ (deprecated 14.0), iPadOS 4.2+ (deprecated 14.0), Mac Catalyst 13.1+ (deprecated 14.0), macOS 10.7+ (deprecated 11.0), tvOS 9.0+ (deprecated 14.0), watchOS 1.0+ (deprecated 7.0)"
---

# locationManager(_:didChangeAuthorization:)

*Instance Method*

Tells the delegate its authorization status when the app creates the location manager and when the authorization status changes.

**Availability:** iOS 4.2+ (deprecated 14.0), iPadOS 4.2+ (deprecated 14.0), Mac Catalyst 13.1+ (deprecated 14.0), macOS 10.7+ (deprecated 11.0), tvOS 9.0+ (deprecated 14.0), watchOS 1.0+ (deprecated 7.0)

```swift
optional func locationManager(_ manager: CLLocationManager, didChangeAuthorization status: CLAuthorizationStatus)
```

## Parameters

- `manager`: The location manager object reporting the event.
- `status`: The authorization status for the app.

## See Also

### Responding to authorization changes

- [`locationManagerDidChangeAuthorization(_:)`](locationmanagerdidchangeauthorization(__)~8b29bd.md) — Tells the delegate when the app creates the location manager and when the authorization status changes.
