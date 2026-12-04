---
title: "CMHeadphoneActivityManager.ActivityHandler"
path: /documentation/coremotion/cmheadphoneactivitymanager/activityhandler
url: https://developer.apple.com/documentation/coremotion/cmheadphoneactivitymanager/activityhandler
kind: typealias
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, watchOS 2.0+"
---

# CMHeadphoneActivityManager.ActivityHandler

*Type Alias*

The type for a handler to be invoked when headphone motion activity data is available.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, watchOS 2.0+

```swift
typealias ActivityHandler = (CMMotionActivity?, (any Error)?) -> Void
```

## See Also

### Supporting Types

- [`CMHeadphoneActivityManager.Status`](status.md) — Headphone connection status updates.
- [`CMHeadphoneActivityManager.StatusHandler`](statushandler.md) — The type for a handler to be invoked with status updates.
