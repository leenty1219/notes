---
title: "isActivityAvailable()"
path: /documentation/coremotion/cmmotionactivitymanager/isactivityavailable()
url: https://developer.apple.com/documentation/coremotion/cmmotionactivitymanager/isactivityavailable()
kind: method
module: Core Motion
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, watchOS 2.0+"
---

# isActivityAvailable()

*Type Method*

Returns a Boolean indicating whether motion data is available on the current device.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, watchOS 2.0+

```swift
class func isActivityAvailable() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if motion data is available or [`false`](../../swift/false.md) if it is not.

## Discussion

Motion data is not available on all iOS devices. Use this method to determine if support is available on the current device.

## See Also

### Determining Activity Availability

- [`authorizationStatus()`](authorizationstatus().md) — Returns a value indicating whether the app is authorized to retrieve stored motion data.
- [`CMAuthorizationStatus`](../cmauthorizationstatus.md) — The authorization status for motion-related features.
