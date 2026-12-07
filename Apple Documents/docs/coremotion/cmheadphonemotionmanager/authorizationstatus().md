---
title: "authorizationStatus()"
path: /documentation/coremotion/cmheadphonemotionmanager/authorizationstatus()
url: https://developer.apple.com/documentation/coremotion/cmheadphonemotionmanager/authorizationstatus()
kind: method
module: Core Motion
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 14.0+, watchOS 7.0+"
---

# authorizationStatus()

*Type Method*

Returns the authorization status for monitoring headphone motion.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 14.0+, watchOS 7.0+

```swift
class func authorizationStatus() -> CMAuthorizationStatus
```

## See Also

### Checking Availability

- [`isDeviceMotionAvailable`](isdevicemotionavailable.md) — A Boolean value that indicates whether the current device supports the headphone motion manager.
- [`isDeviceMotionActive`](isdevicemotionactive.md) — A Boolean value that indicates whether the headphone motion manager is active.
- [`isConnectionStatusActive`](isconnectionstatusactive.md)
