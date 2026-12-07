---
title: "userNotificationCenter(_:didDeliver:)"
path: /documentation/foundation/nsusernotificationcenterdelegate/usernotificationcenter(_:diddeliver:)
url: https://developer.apple.com/documentation/foundation/nsusernotificationcenterdelegate/usernotificationcenter(_:diddeliver:)
kind: method
module: Foundation
platforms: "macOS 10.8+ (deprecated 11.0)"
---

# userNotificationCenter(_:didDeliver:)

*Instance Method*

Sent to the delegate when a notification delivery date has arrived.

**Availability:** macOS 10.8+ (deprecated 11.0)

```swift
optional func userNotificationCenter(_ center: NSUserNotificationCenter, didDeliver notification: NSUserNotification)
```

## Parameters

- `center`: The user notification center.
- `notification`: The user notification object.

## Discussion

This method is always called, regardless of your application state and even if you deliver the user notification yourself using [`deliver(_:)`](../nsusernotificationcenter/deliver(__)~2f358f.md).

This delegate method is invoked before the [`userNotificationCenter(_:shouldPresent:)`](usernotificationcenter(__shouldpresent_)~73e274.md) delegate method.

## See Also

### User Notification Delivery Information

- [`userNotificationCenter(_:didActivate:)`](usernotificationcenter(__didactivate_)~d5573d.md) — Sent to the delegate when a user clicks on a user notification presented by the user notification center. *(deprecated)*
