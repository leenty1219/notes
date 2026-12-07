---
title: "dequeueNotifications(matching:coalesceMask:)"
path: /documentation/foundation/notificationqueue/dequeuenotifications(matching:coalescemask:)
url: https://developer.apple.com/documentation/foundation/notificationqueue/dequeuenotifications(matching:coalescemask:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dequeueNotifications(matching:coalesceMask:)

*Instance Method*

Removes all notifications from the queue that match a provided notification using provided matching criteria.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func dequeueNotifications(matching notification: Notification, coalesceMask: Int)
```

## Parameters

- `notification`: The notification used for matching notifications to remove from the notification queue.
- `coalesceMask`: A mask indicating what criteria to use when matching attributes of `notification` to attributes of notifications in the queue. The mask is created by combining any of the constants [`none`](notificationcoalescing/none.md), [`onName`](notificationcoalescing/onname.md), and [`onSender`](notificationcoalescing/onsender.md).

## See Also

### Managing Notifications

- [`enqueue(_:postingStyle:coalesceMask:forModes:)`](enqueue(__postingstyle_coalescemask_formodes_)~88b4c6.md) — Adds a notification to the notification queue with a specified posting style, criteria for coalescing, and run loop mode.
- [`enqueue(_:postingStyle:)`](enqueue(__postingstyle_)~c9a6a7.md) — Adds a notification to the notification queue with a specified posting style.
