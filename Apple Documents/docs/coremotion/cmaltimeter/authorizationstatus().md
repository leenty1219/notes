---
title: "authorizationStatus()"
path: /documentation/coremotion/cmaltimeter/authorizationstatus()
url: https://developer.apple.com/documentation/coremotion/cmaltimeter/authorizationstatus()
kind: method
module: Core Motion
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, watchOS 4.0+"
---

# authorizationStatus()

*Type Method*

Returns a value indicating whether the app is authorized to retrieve altimeter data.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, watchOS 4.0+

```swift
class func authorizationStatus() -> CMAuthorizationStatus
```

## See Also

### Determining Altitude Availability

- [`isAbsoluteAltitudeAvailable()`](isabsolutealtitudeavailable().md) — Returns a Boolean value indicating whether the current device reports changes in the absolute altitude.
- [`isRelativeAltitudeAvailable()`](isrelativealtitudeavailable().md) — Returns a Boolean value indicating whether the current device supports generating data for relative altitude changes.
- [`CMAuthorizationStatus`](../cmauthorizationstatus.md) — The authorization status for motion-related features.
