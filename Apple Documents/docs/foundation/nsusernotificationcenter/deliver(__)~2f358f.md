---
title: "deliver(_:)"
path: /documentation/foundation/nsusernotificationcenter/deliver(_:)
url: https://developer.apple.com/documentation/foundation/nsusernotificationcenter/deliver(_:)
kind: method
module: Foundation
platforms: "macOS 10.8+ (deprecated 11.0)"
---

# deliver(_:)

*Instance Method*

Deliver the specified user notification.

**Availability:** macOS 10.8+ (deprecated 11.0)

```swift
func deliver(_ notification: NSUserNotification)
```

## Parameters

- `notification`: The user notification.

## Discussion

The notification will be presented to the user (subject to the user’s preferences). The [`isPresented`](../nsusernotification/ispresented.md) property of the [`NSUserNotification`](../nsusernotification.md) object will always be set to [`true`](../../swift/true.md) if a notification is delivered using this method.

## See Also

### Related Documentation

- [`removeScheduledNotification(_:)`](removeschedulednotification(__)~e0c8ad.md) — Removes the specified user notification for the scheduled notifications. *(deprecated)*

### Managing the Delivered Notifications

- [`deliveredNotifications`](deliverednotifications.md) — An array of all user notifications delivered to the notification center. *(deprecated)*
- [`removeDeliveredNotification(_:)`](removedeliverednotification(__)~87825a.md) — Remove a delivered user notification from the user notification center. *(deprecated)*
- [`removeAllDeliveredNotifications()`](removealldeliverednotifications().md) — Remove all delivered user notifications from the user notification center. *(deprecated)*
