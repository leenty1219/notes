---
title: "isRelativeAltitudeAvailable()"
path: /documentation/coremotion/cmaltimeter/isrelativealtitudeavailable()
url: https://developer.apple.com/documentation/coremotion/cmaltimeter/isrelativealtitudeavailable()
kind: method
module: Core Motion
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, watchOS 2.0+"
---

# isRelativeAltitudeAvailable()

*Type Method*

Returns a Boolean value indicating whether the current device supports generating data for relative altitude changes.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, watchOS 2.0+

```swift
class func isRelativeAltitudeAvailable() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if the device supports relative altitude changes or [`false`](../../swift/false.md) if it does not.

## Discussion

Use this method to determine if altitude updates are available before calling the [`startRelativeAltitudeUpdates(to:withHandler:)`](startrelativealtitudeupdates(to_withhandler_)~3b24c3.md) method.

## See Also

### Determining Altitude Availability

- [`isAbsoluteAltitudeAvailable()`](isabsolutealtitudeavailable().md) — Returns a Boolean value indicating whether the current device reports changes in the absolute altitude.
- [`authorizationStatus()`](authorizationstatus().md) — Returns a value indicating whether the app is authorized to retrieve altimeter data.
- [`CMAuthorizationStatus`](../cmauthorizationstatus.md) — The authorization status for motion-related features.
