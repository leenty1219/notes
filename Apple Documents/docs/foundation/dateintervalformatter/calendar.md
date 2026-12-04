---
title: "calendar"
path: /documentation/foundation/dateintervalformatter/calendar
url: https://developer.apple.com/documentation/foundation/dateintervalformatter/calendar
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# calendar

*Instance Property*

The calendar to use for date values.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var calendar: Calendar! { get set }
```

## Discussion

The default value of this property is the calendar associated with the current [`locale`](locale.md) object. You can change this value to use a different calendar for interpreting dates.

## See Also

### Configuring the Formatter Options

- [`dateStyle`](datestyle.md) — The style to use when formatting day, month, and year information.
- [`timeStyle`](timestyle.md) — The style to use when formatting hour, minute, and second information.
- [`dateTemplate`](datetemplate.md) — The template for formatting one date and time value.
- [`locale`](locale.md) — The locale to use when formatting date and time values.
- [`timeZone`](timezone.md) — The time zone with which to specify time values.
