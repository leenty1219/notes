---
title: "scheduleNotification(_:)"
path: /documentation/foundation/nsusernotificationcenter/schedulenotification(_:)
url: https://developer.apple.com/documentation/foundation/nsusernotificationcenter/schedulenotification(_:)
kind: method
module: Foundation
platforms: "macOS 10.8+ (deprecated 11.0)"
---

# scheduleNotification(_:)

*Instance Method*

Schedules the specified user notification.

**Availability:** macOS 10.8+ (deprecated 11.0)

```swift
func scheduleNotification(_ notification: NSUserNotification)
```

## Parameters

- `notification`: The user notification.

## Discussion

Scheduled notifications are added to the end of the notification queue.

## See Also

### Related Documentation

- [`deliver(_:)`](deliver(__)~2f358f.md) — Deliver the specified user notification. *(deprecated)*

### Managing the Scheduled Notification Queue

- [`scheduledNotifications`](schedulednotifications.md) — Specifies an array of scheduled user notifications that have not yet been delivered. *(deprecated)*
- [`removeScheduledNotification(_:)`](removeschedulednotification(__)~e0c8ad.md) — Removes the specified user notification for the scheduled notifications. *(deprecated)*
