---
title: "enqueue(_:postingStyle:)"
path: /documentation/foundation/notificationqueue/enqueue(_:postingstyle:)
url: https://developer.apple.com/documentation/foundation/notificationqueue/enqueue(_:postingstyle:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# enqueue(_:postingStyle:)

*Instance Method*

Adds a notification to the notification queue with a specified posting style.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func enqueue(_ notification: Notification, postingStyle: NotificationQueue.PostingStyle)
```

## Parameters

- `notification`: The notification to add to the queue.
- `postingStyle`: The posting style for the notification. The posting style indicates when the notification queue should post the notification to its notification center.

## Discussion

This is a convenience method for calling [`enqueue(_:postingStyle:coalesceMask:forModes:)`](enqueue(__postingstyle_coalescemask_formodes_)~88b4c6.md) with coalescing criteria that will coalesce only notifications that match both the notification’s name and object and the runloop mode [`default`](../runloop/mode/default.md).

## See Also

### Managing Notifications

- [`enqueue(_:postingStyle:coalesceMask:forModes:)`](enqueue(__postingstyle_coalescemask_formodes_)~88b4c6.md) — Adds a notification to the notification queue with a specified posting style, criteria for coalescing, and run loop mode.
- [`dequeueNotifications(matching:coalesceMask:)`](dequeuenotifications(matching_coalescemask_)~ce1456.md) — Removes all notifications from the queue that match a provided notification using provided matching criteria.
