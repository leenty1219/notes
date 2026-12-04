---
title: "isStatusAvailable"
path: /documentation/coremotion/cmheadphoneactivitymanager/isstatusavailable
url: https://developer.apple.com/documentation/coremotion/cmheadphoneactivitymanager/isstatusavailable
kind: property
module: Core Motion
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, watchOS 11.0+"
---

# isStatusAvailable

*Instance Property*

A Boolean value that indicates whether the current device supports headphone status.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, watchOS 11.0+

```swift
var isStatusAvailable: Bool { get }
```

## See Also

### Checking Availability

- [`isActivityAvailable`](isactivityavailable.md) — A Boolean value that indicates whether the current device supports headphone activity.
- [`isActivityActive`](isactivityactive.md) — A Boolean value that indicates whether headphone motion activity is active.
- [`isStatusActive`](isstatusactive.md) — A Boolean value that indicates whether headphone status is active.
- [`authorizationStatus()`](authorizationstatus().md) — Returns the authorization status for monitoring headphone activity.
