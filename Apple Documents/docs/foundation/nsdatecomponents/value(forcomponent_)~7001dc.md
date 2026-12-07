---
title: "value(forComponent:)"
path: /documentation/foundation/nsdatecomponents/value(forcomponent:)
url: https://developer.apple.com/documentation/foundation/nsdatecomponents/value(forcomponent:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# value(forComponent:)

*Instance Method*

Returns the value for a given calendar unit.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func value(forComponent unit: NSCalendar.Unit) -> Int
```

## Parameters

- `unit`: The calendar unit for which to retrieve its value. Do not pass [`calendar`](../nscalendar/unit/calendar.md) or [`timeZone`](../nscalendar/unit/timezone.md).

## Return Value

The value for the given calendar unit.

## Discussion

This method allows for component values to be retrieved for an [`NSCalendar.Unit`](../nscalendar/unit.md) value.

## See Also

### Accessing Components as Calendrical Units

- [`setValue(_:forComponent:)`](setvalue(__forcomponent_)~a21176.md) — Sets a value for a given calendar unit.
- [`NSCalendar.Unit`](../nscalendar/unit.md) — Calendrical units such as year, month, day and hour.
