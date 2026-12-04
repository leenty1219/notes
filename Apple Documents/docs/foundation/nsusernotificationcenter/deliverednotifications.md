---
title: "deliveredNotifications"
path: /documentation/foundation/nsusernotificationcenter/deliverednotifications
url: https://developer.apple.com/documentation/foundation/nsusernotificationcenter/deliverednotifications
kind: property
module: Foundation
platforms: "macOS 10.8+ (deprecated 11.0)"
---

# deliveredNotifications

*Instance Property*

An array of all user notifications delivered to the notification center.

**Availability:** macOS 10.8+ (deprecated 11.0)

```swift
var deliveredNotifications: [NSUserNotification] { get }
```

## Discussion

The number of notifications the user actually sees in the user interface may be less than the size of this array.

Note that these may or may not have been actually presented to the user. See the [`isPresented`](../nsusernotification/ispresented.md) property in the [`NSUserNotification`](../nsusernotification.md) class.

> **Note**
>
>  A scheduled user notification that specifies a [`deliveryRepeatInterval`](../nsusernotification/deliveryrepeatinterval.md) remains in the [`scheduledNotifications`](schedulednotifications.md) list, even though it has been delivered.  The item that goes into the `deliveredNotifications` list is a copy of the user notification item.

## See Also

### Managing the Delivered Notifications

- [`deliver(_:)`](deliver(__)~2f358f.md) — Deliver the specified user notification. *(deprecated)*
- [`removeDeliveredNotification(_:)`](removedeliverednotification(__)~87825a.md) — Remove a delivered user notification from the user notification center. *(deprecated)*
- [`removeAllDeliveredNotifications()`](removealldeliverednotifications().md) — Remove all delivered user notifications from the user notification center. *(deprecated)*
