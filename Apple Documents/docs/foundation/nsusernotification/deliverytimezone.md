---
title: "deliveryTimeZone"
path: /documentation/foundation/nsusernotification/deliverytimezone
url: https://developer.apple.com/documentation/foundation/nsusernotification/deliverytimezone
kind: property
module: Foundation
platforms: "macOS 10.8+ (deprecated 11.0)"
---

# deliveryTimeZone

*Instance Property*

Specify the time zone to interpret the delivery date in.

**Availability:** macOS 10.8+ (deprecated 11.0)

```swift
var deliveryTimeZone: TimeZone? { get set }
```

## Discussion

If this value is `nil` and the user switches time zones, the notification center will adjust the time of presentation to account for the time zone change.

If a notification should be delivered at a time in a specific time zone (regardless of whether the user switches time zones), set this value to the specific time zone, for example the current time zone.

## See Also

### Delivery Timing

- [`deliveryDate`](deliverydate.md) — Specifies when the notification should be delivered. *(deprecated)*
- [`actualDeliveryDate`](actualdeliverydate.md) — The date this notification was actually delivered. *(deprecated)*
- [`deliveryRepeatInterval`](deliveryrepeatinterval.md) — Specifies the date components that control how often a user notification is repeated. *(deprecated)*
