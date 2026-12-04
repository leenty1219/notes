---
title: "isAbsoluteAltitudeAvailable()"
path: /documentation/coremotion/cmaltimeter/isabsolutealtitudeavailable()
url: https://developer.apple.com/documentation/coremotion/cmaltimeter/isabsolutealtitudeavailable()
kind: method
module: Core Motion
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, watchOS 8.0+"
---

# isAbsoluteAltitudeAvailable()

*Type Method*

Returns a Boolean value indicating whether the current device reports changes in the absolute altitude.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, watchOS 8.0+

```swift
class func isAbsoluteAltitudeAvailable() -> Bool
```

## Discussion

Use this method to determine if altitude updates are available before calling the [`startAbsoluteAltitudeUpdates(to:withHandler:)`](startabsolutealtitudeupdates(to_withhandler_)~3d192e.md) method.

> **Note**
>
>  Absolute altitude is only available on iPhone 12 and later and Apple Watch 6 or SE and later.

## See Also

### Determining Altitude Availability

- [`isRelativeAltitudeAvailable()`](isrelativealtitudeavailable().md) — Returns a Boolean value indicating whether the current device supports generating data for relative altitude changes.
- [`authorizationStatus()`](authorizationstatus().md) — Returns a value indicating whether the app is authorized to retrieve altimeter data.
- [`CMAuthorizationStatus`](../cmauthorizationstatus.md) — The authorization status for motion-related features.
