---
title: "deliveryDate"
path: /documentation/foundation/nsusernotification/deliverydate
url: https://developer.apple.com/documentation/foundation/nsusernotification/deliverydate
kind: property
module: Foundation
platforms: "macOS 10.8+ (deprecated 11.0)"
---

# deliveryDate

*Instance Property*

Specifies when the notification should be delivered.

**Availability:** macOS 10.8+ (deprecated 11.0)

```swift
var deliveryDate: Date? { get set }
```

## Discussion

The delivery date is specified in an absolute time.

After a notification is delivered, it may be presented to the user.

## See Also

### Delivery Timing

- [`actualDeliveryDate`](actualdeliverydate.md) — The date this notification was actually delivered. *(deprecated)*
- [`deliveryRepeatInterval`](deliveryrepeatinterval.md) — Specifies the date components that control how often a user notification is repeated. *(deprecated)*
- [`deliveryTimeZone`](deliverytimezone.md) — Specify the time zone to interpret the delivery date in. *(deprecated)*
