---
title: "NSUserNotificationCenterDelegate"
path: /documentation/foundation/nsusernotificationcenterdelegate
url: https://developer.apple.com/documentation/foundation/nsusernotificationcenterdelegate
kind: protocol
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSUserNotificationCenterDelegate

*Protocol*

An interface that enables customizing the behavior of the default notification center.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
protocol NSUserNotificationCenterDelegate : NSObjectProtocol
```

## Topics

### User Notification Delivery Information

- [`userNotificationCenter(_:didDeliver:)`](nsusernotificationcenterdelegate/usernotificationcenter(__diddeliver_)~feb304.md) — Sent to the delegate when a notification delivery date has arrived. *(deprecated)*
- [`userNotificationCenter(_:didActivate:)`](nsusernotificationcenterdelegate/usernotificationcenter(__didactivate_)~d5573d.md) — Sent to the delegate when a user clicks on a user notification presented by the user notification center. *(deprecated)*

### User Notification Display Override

- [`userNotificationCenter(_:shouldPresent:)`](nsusernotificationcenterdelegate/usernotificationcenter(__shouldpresent_)~73e274.md) — Sent to the delegate when the user notification center has decided not to present your notification. *(deprecated)*

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### User Notifications

- [`NSUserNotification`](nsusernotification.md) — A notification that can be scheduled for display in the notification center. *(deprecated)*
- [`NSUserNotificationAction`](nsusernotificationaction.md) — An action that the user can take in response to receiving a notification. *(deprecated)*
- [`NSUserNotificationCenter`](nsusernotificationcenter.md) — An object that delivers notifications from apps to the user. *(deprecated)*
