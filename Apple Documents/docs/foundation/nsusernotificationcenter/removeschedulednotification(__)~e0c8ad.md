---
title: "removeScheduledNotification(_:)"
path: /documentation/foundation/nsusernotificationcenter/removeschedulednotification(_:)
url: https://developer.apple.com/documentation/foundation/nsusernotificationcenter/removeschedulednotification(_:)
kind: method
module: Foundation
platforms: "macOS 10.8+ (deprecated 11.0)"
---

# removeScheduledNotification(_:)

*Instance Method*

Removes the specified user notification for the scheduled notifications.

**Availability:** macOS 10.8+ (deprecated 11.0)

```swift
func removeScheduledNotification(_ notification: NSUserNotification)
```

## Parameters

- `notification`: The user notification.

## Discussion

If the user notification’s [`deliveryDate`](../nsusernotification/deliverydate.md) occurs before the cancellation finishes, the notification may still be delivered.

If the notification is not in the scheduled list, nothing happens.

## See Also

### Managing the Scheduled Notification Queue

- [`scheduleNotification(_:)`](schedulenotification(__)~48e942.md) — Schedules the specified user notification. *(deprecated)*
- [`scheduledNotifications`](schedulednotifications.md) — Specifies an array of scheduled user notifications that have not yet been delivered. *(deprecated)*
