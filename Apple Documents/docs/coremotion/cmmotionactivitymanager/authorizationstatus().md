---
title: "authorizationStatus()"
path: /documentation/coremotion/cmmotionactivitymanager/authorizationstatus()
url: https://developer.apple.com/documentation/coremotion/cmmotionactivitymanager/authorizationstatus()
kind: method
module: Core Motion
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, watchOS 4.0+"
---

# authorizationStatus()

*Type Method*

Returns a value indicating whether the app is authorized to retrieve stored motion data.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, watchOS 4.0+

```swift
class func authorizationStatus() -> CMAuthorizationStatus
```

## See Also

### Determining Activity Availability

- [`isActivityAvailable()`](isactivityavailable().md) — Returns a Boolean indicating whether motion data is available on the current device.
- [`CMAuthorizationStatus`](../cmauthorizationstatus.md) — The authorization status for motion-related features.
