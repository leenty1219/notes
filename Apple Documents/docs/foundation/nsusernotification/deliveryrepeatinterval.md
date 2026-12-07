---
title: "deliveryRepeatInterval"
path: /documentation/foundation/nsusernotification/deliveryrepeatinterval
url: https://developer.apple.com/documentation/foundation/nsusernotification/deliveryrepeatinterval
kind: property
module: Foundation
platforms: "macOS 10.8+ (deprecated 11.0)"
---

# deliveryRepeatInterval

*Instance Property*

Specifies the date components that control how often a user notification is repeated.

**Availability:** macOS 10.8+ (deprecated 11.0)

```swift
var deliveryRepeatInterval: DateComponents? { get set }
```

## Discussion

This value may be `nil` if the notification should not repeat.

The date component values are relative to the date the notification was delivered.

If the calendar value of the `deliveryRepeatInterval` is `nil`, the current calendar is used to calculate the repeat interval. For example, if a notification should repeat every hour, set the `hour` property of the `deliveryRepeatInterval` to `1`.

This value is ignored unless the user notification is scheduled with the [`NSUserNotificationCenter`](../nsusernotificationcenter.md) object.

## See Also

### Delivery Timing

- [`deliveryDate`](deliverydate.md) — Specifies when the notification should be delivered. *(deprecated)*
- [`actualDeliveryDate`](actualdeliverydate.md) — The date this notification was actually delivered. *(deprecated)*
- [`deliveryTimeZone`](deliverytimezone.md) — Specify the time zone to interpret the delivery date in. *(deprecated)*
