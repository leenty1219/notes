---
title: "ISO8601Format(_:)"
path: /documentation/foundation/date/iso8601format(_:)
url: https://developer.apple.com/documentation/foundation/date/iso8601format(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# ISO8601Format(_:)

*Instance Method*

Generates a locale-aware string representation of a date using the ISO 8601 date format.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func ISO8601Format(_ style: Date.ISO8601FormatStyle = .init()) -> String
```

## Parameters

- `style`: A customized [`Date.ISO8601FormatStyle`](iso8601formatstyle.md) to apply. By default, the method applies an unmodified ISO 8601 format style.

## Return Value

A string, formatted according to the specified style.

## Discussion

Calling this method is equivalent to passing a [`Date.ISO8601FormatStyle`](iso8601formatstyle.md) to a date’s [`formatted()`](formatted().md) method.

## See Also

### Formatting a Date

- [`formatted()`](formatted().md) — Generates a locale-aware string representation of a date using the default date format style.
- [`formatted(date:time:)`](formatted(date_time_)~0d3444.md) — Generates a locale-aware string representation of a date using specified date and time format styles.
- [`formatted(_:)`](formatted(__)~a4aaa2.md) — Generates a locale-aware string representation of a date using the specified date format style.
- [`Date.FormatStyle`](formatstyle.md) — A structure that creates a locale-appropriate string representation of a date instance and converts strings of dates and times into date instances.
- [`Date.RelativeFormatStyle`](relativeformatstyle.md) — A format style that forms locale-aware string representations of a relative date or time.
- [`Date.IntervalFormatStyle`](intervalformatstyle.md) — A format style that creates string representations of date intervals.
- [`Date.ISO8601FormatStyle`](iso8601formatstyle.md) — A type that converts between dates and their ISO-8601 string representations.
