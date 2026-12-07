---
title: "removeDeliveredNotification(_:)"
path: /documentation/foundation/nsusernotificationcenter/removedeliverednotification(_:)
url: https://developer.apple.com/documentation/foundation/nsusernotificationcenter/removedeliverednotification(_:)
kind: method
module: Foundation
platforms: "macOS 10.8+ (deprecated 11.0)"
---

# removeDeliveredNotification(_:)

*Instance Method*

Remove a delivered user notification from the user notification center.

**Availability:** macOS 10.8+ (deprecated 11.0)

```swift
func removeDeliveredNotification(_ notification: NSUserNotification)
```

## Parameters

- `notification`: The user notification.

## Discussion

If the user notification is not in [`deliveredNotifications`](deliverednotifications.md), nothing happens.

## See Also

### Managing the Delivered Notifications

- [`deliver(_:)`](deliver(__)~2f358f.md) — Deliver the specified user notification. *(deprecated)*
- [`deliveredNotifications`](deliverednotifications.md) — An array of all user notifications delivered to the notification center. *(deprecated)*
- [`removeAllDeliveredNotifications()`](removealldeliverednotifications().md) — Remove all delivered user notifications from the user notification center. *(deprecated)*
