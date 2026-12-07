---
title: "authorizationStatus()"
path: /documentation/coremotion/cmheadphoneactivitymanager/authorizationstatus()
url: https://developer.apple.com/documentation/coremotion/cmheadphoneactivitymanager/authorizationstatus()
kind: method
module: Core Motion
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, watchOS 11.0+"
---

# authorizationStatus()

*Type Method*

Returns the authorization status for monitoring headphone activity.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, watchOS 11.0+

```swift
class func authorizationStatus() -> CMAuthorizationStatus
```

## See Also

### Checking Availability

- [`isActivityAvailable`](isactivityavailable.md) — A Boolean value that indicates whether the current device supports headphone activity.
- [`isActivityActive`](isactivityactive.md) — A Boolean value that indicates whether headphone motion activity is active.
- [`isStatusAvailable`](isstatusavailable.md) — A Boolean value that indicates whether the current device supports headphone status.
- [`isStatusActive`](isstatusactive.md) — A Boolean value that indicates whether headphone status is active.
