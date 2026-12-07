---
title: "CMHeadphoneActivityManager.StatusHandler"
path: /documentation/coremotion/cmheadphoneactivitymanager/statushandler
url: https://developer.apple.com/documentation/coremotion/cmheadphoneactivitymanager/statushandler
kind: typealias
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, watchOS 2.0+"
---

# CMHeadphoneActivityManager.StatusHandler

*Type Alias*

The type for a handler to be invoked with status updates.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, watchOS 2.0+

```swift
typealias StatusHandler = (CMHeadphoneActivityManager.Status, (any Error)?) -> Void
```

## See Also

### Supporting Types

- [`CMHeadphoneActivityManager.Status`](status.md) — Headphone connection status updates.
- [`CMHeadphoneActivityManager.ActivityHandler`](activityhandler.md) — The type for a handler to be invoked when headphone motion activity data is available.
