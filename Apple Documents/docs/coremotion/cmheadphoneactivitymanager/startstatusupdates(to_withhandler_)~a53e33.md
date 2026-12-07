---
title: "startStatusUpdates(to:withHandler:)"
path: /documentation/coremotion/cmheadphoneactivitymanager/startstatusupdates(to:withhandler:)
url: https://developer.apple.com/documentation/coremotion/cmheadphoneactivitymanager/startstatusupdates(to:withhandler:)
kind: method
module: Core Motion
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, watchOS 11.0+"
---

# startStatusUpdates(to:withHandler:)

*Instance Method*

Starts headphone status updates, providing data to the given handler through the given queue.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, watchOS 11.0+

```swift
func startStatusUpdates(to queue: OperationQueue, withHandler handler: @escaping CMHeadphoneActivityManager.StatusHandler)
```

## Discussion

If a compatible set of headphones is already connected before you call this method, the handler is called with a status update of [`CMHeadphoneActivityManager.Status.connected`](status/connected.md) for the connected headphones.

## See Also

### Starting and Stopping Updates

- [`startActivityUpdates(to:withHandler:)`](startactivityupdates(to_withhandler_)~5bc43b.md) — Starts headphone activity updates, providing data to the given handler through the given queue.
- [`stopActivityUpdates()`](stopactivityupdates().md) — Stops headphone activity updates.
- [`stopStatusUpdates()`](stopstatusupdates().md) — Stops headphone status updates.
