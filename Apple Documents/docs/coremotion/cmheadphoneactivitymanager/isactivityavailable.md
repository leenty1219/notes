---
title: "isActivityAvailable"
path: /documentation/coremotion/cmheadphoneactivitymanager/isactivityavailable
url: https://developer.apple.com/documentation/coremotion/cmheadphoneactivitymanager/isactivityavailable
kind: property
module: Core Motion
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, watchOS 11.0+"
---

# isActivityAvailable

*Instance Property*

A Boolean value that indicates whether the current device supports headphone activity.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, watchOS 11.0+

```swift
var isActivityAvailable: Bool { get }
```

## Discussion

If the device supports headphone activity, start status updates and then wait for an update that indicates supported headphones are connected.

## See Also

### Checking Availability

- [`isActivityActive`](isactivityactive.md) — A Boolean value that indicates whether headphone motion activity is active.
- [`isStatusAvailable`](isstatusavailable.md) — A Boolean value that indicates whether the current device supports headphone status.
- [`isStatusActive`](isstatusactive.md) — A Boolean value that indicates whether headphone status is active.
- [`authorizationStatus()`](authorizationstatus().md) — Returns the authorization status for monitoring headphone activity.
