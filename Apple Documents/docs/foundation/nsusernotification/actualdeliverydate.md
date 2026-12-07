---
title: "actualDeliveryDate"
path: /documentation/foundation/nsusernotification/actualdeliverydate
url: https://developer.apple.com/documentation/foundation/nsusernotification/actualdeliverydate
kind: property
module: Foundation
platforms: "macOS 10.8+ (deprecated 11.0)"
---

# actualDeliveryDate

*Instance Property*

The date this notification was actually delivered.

**Availability:** macOS 10.8+ (deprecated 11.0)

```swift
var actualDeliveryDate: Date? { get }
```

## Discussion

The notification center will set this value if a notification is put in the scheduled list and the delivery time arrives.

If the notification is delivered directly using the [`deliver(_:)`](../nsusernotificationcenter/deliver(__)~2f358f.md) method of the [`NSUserNotificationCenter`](../nsusernotificationcenter.md) class, this value is set to the [`deliveryDate`](deliverydate.md) value. If the [`deliveryDate`](deliverydate.md) value `nil`  this value is set to the current date.

This value is used to sort the list of notifications in the user interface.

## See Also

### Delivery Timing

- [`deliveryDate`](deliverydate.md) — Specifies when the notification should be delivered. *(deprecated)*
- [`deliveryRepeatInterval`](deliveryrepeatinterval.md) — Specifies the date components that control how often a user notification is repeated. *(deprecated)*
- [`deliveryTimeZone`](deliverytimezone.md) — Specify the time zone to interpret the delivery date in. *(deprecated)*
