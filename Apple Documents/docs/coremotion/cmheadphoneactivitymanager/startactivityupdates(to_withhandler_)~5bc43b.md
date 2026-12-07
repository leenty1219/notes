---
title: "startActivityUpdates(to:withHandler:)"
path: /documentation/coremotion/cmheadphoneactivitymanager/startactivityupdates(to:withhandler:)
url: https://developer.apple.com/documentation/coremotion/cmheadphoneactivitymanager/startactivityupdates(to:withhandler:)
kind: method
module: Core Motion
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, watchOS 11.0+"
---

# startActivityUpdates(to:withHandler:)

*Instance Method*

Starts headphone activity updates, providing data to the given handler through the given queue.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, watchOS 11.0+

```swift
func startActivityUpdates(to queue: OperationQueue, withHandler handler: @escaping CMHeadphoneActivityManager.ActivityHandler)
```

## See Also

### Starting and Stopping Updates

- [`stopActivityUpdates()`](stopactivityupdates().md) — Stops headphone activity updates.
- [`startStatusUpdates(to:withHandler:)`](startstatusupdates(to_withhandler_)~a53e33.md) — Starts headphone status updates, providing data to the given handler through the given queue.
- [`stopStatusUpdates()`](stopstatusupdates().md) — Stops headphone status updates.
