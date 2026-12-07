---
title: "dayOfYear(_:)"
path: /documentation/foundation/date/formatstyle/dayofyear(_:)
url: https://developer.apple.com/documentation/foundation/date/formatstyle/dayofyear(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# dayOfYear(_:)

*Instance Method*

Modifies the date format style to use the specified day of the year format style.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func dayOfYear(_ format: Date.FormatStyle.Symbol.DayOfYear = .defaultDigits) -> Date.FormatStyle
```

## Parameters

- `format`: The day of the year format style applied to the date format style.

## Return Value

A date format style modified to include the specified day of the year style.

## Discussion

Values of [`Date.FormatStyle.Symbol.DayOfYear`](symbol/dayofyear.md) are [`defaultDigits`](symbol/dayofyear/defaultdigits.md), [`threeDigits`](symbol/dayofyear/threedigits.md), and [`twoDigits`](symbol/dayofyear/twodigits.md).

This example shows a variety of [`Date.FormatStyle.Symbol.DayOfYear`](symbol/dayofyear.md) formats applied to a date:

```swift
let meetingDate = Date() // Feb 9, 2021 at 3:00 PM
meetingDate.formatted(Date.FormatStyle().dayOfYear(.defaultDigits)) // 40
meetingDate.formatted(Date.FormatStyle().dayOfYear(.twoDigits)) // 40
meetingDate.formatted(Date.FormatStyle().dayOfYear(.threeDigits)) // 040
meetingDate.formatted(Date.FormatStyle().dayOfYear()) // 40

```

If you don’t provide a format, the [`defaultDigits`](symbol/dayofyear/defaultdigits.md) static variable is the default format.

For more information about formatting dates, see [`Date.FormatStyle`](../formatstyle.md).

## See Also

### Specifying the Date Format

- [`day(_:)`](day(__)~696d9b.md) — Modifies the date format style to use the specified day format style.
- [`era(_:)`](era(__)~b189f1.md) — Modifies the date format style to use the specified era format style.
- [`month(_:)`](month(__)~fd0916.md) — Modifies the date format style to use the specified month format style.
- [`quarter(_:)`](quarter(__)~335f9b.md) — Modifies the date format style to use the specified quarter format style.
- [`week(_:)`](week(__)~194973.md) — Modifies the date format style to use the specified week format style.
- [`weekday(_:)`](weekday(__)~eb766e.md) — Modifies the date format style to use the specified weekday format style.
- [`year(_:)`](year(__)~1fdd11.md) — Modifies the date format style to use the specified year format style.
- [`Date.FormatStyle.DateStyle`](datestyle.md) — Type that defines date styles varied in length or components included.
