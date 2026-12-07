---
title: "setValue(_:forComponent:)"
path: /documentation/foundation/nsdatecomponents/setvalue(_:forcomponent:)
url: https://developer.apple.com/documentation/foundation/nsdatecomponents/setvalue(_:forcomponent:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setValue(_:forComponent:)

*Instance Method*

Sets a value for a given calendar unit.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setValue(_ value: Int, forComponent unit: NSCalendar.Unit)
```

## Parameters

- `value`: The value to set for the `unit` component.
- `unit`: The calendar unit for which to set `value`. Do not pass [`calendar`](../nscalendar/unit/calendar.md) or [`timeZone`](../nscalendar/unit/timezone.md).

## Discussion

This method allows for component values to be set for an [`NSCalendar.Unit`](../nscalendar/unit.md) value.

## See Also

### Accessing Components as Calendrical Units

- [`value(forComponent:)`](value(forcomponent_)~7001dc.md) — Returns the value for a given calendar unit.
- [`NSCalendar.Unit`](../nscalendar/unit.md) — Calendrical units such as year, month, day and hour.
