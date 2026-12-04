---
title: "formatted()"
path: /documentation/foundation/date/formatted()
url: https://developer.apple.com/documentation/foundation/date/formatted()
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# formatted()

*Instance Method*

Generates a locale-aware string representation of a date using the default date format style.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func formatted() -> String
```

## Return Value

A string, formatted according to the default style.

## Discussion

Use the [`formatted()`](formatted().md) method to apply the default format style to a date, as in the following example:

```swift
let birthday = Date()
print(birthday.formatted())
// 6/4/2021, 2:24 PM
```

The default date format style uses the `numeric` date style and the `shortened` time style.

To customize the formatted measurement string, use either the [`formatted(_:)`](formatted(__)~a4aaa2.md) method and include a `Measurement.FormatStyle` or the [`formatted(date:time:)`](formatted(date_time_)~0d3444.md) and include a date and time style.

For more information about formatting dates, see [`Date.FormatStyle`](formatstyle.md).

## See Also

### Formatting a Date

- [`formatted(date:time:)`](formatted(date_time_)~0d3444.md) — Generates a locale-aware string representation of a date using specified date and time format styles.
- [`formatted(_:)`](formatted(__)~a4aaa2.md) — Generates a locale-aware string representation of a date using the specified date format style.
- [`Date.FormatStyle`](formatstyle.md) — A structure that creates a locale-appropriate string representation of a date instance and converts strings of dates and times into date instances.
- [`Date.RelativeFormatStyle`](relativeformatstyle.md) — A format style that forms locale-aware string representations of a relative date or time.
- [`Date.IntervalFormatStyle`](intervalformatstyle.md) — A format style that creates string representations of date intervals.
- [`ISO8601Format(_:)`](iso8601format(__)~89279c.md) — Generates a locale-aware string representation of a date using the ISO 8601 date format.
- [`Date.ISO8601FormatStyle`](iso8601formatstyle.md) — A type that converts between dates and their ISO-8601 string representations.
