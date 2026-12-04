---
title: "month(_:)"
path: /documentation/foundation/date/formatstyle/month(_:)
url: https://developer.apple.com/documentation/foundation/date/formatstyle/month(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# month(_:)

*Instance Method*

Modifies the date format style to use the specified month format style.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func month(_ format: Date.FormatStyle.Symbol.Month = .abbreviated) -> Date.FormatStyle
```

## Parameters

- `format`: The month format style applied to the date format style.

## Return Value

A date format style modified to include the specified month style.

## Discussion

Possible values of [`Date.FormatStyle.Symbol.Month`](symbol/month.md) include [`abbreviated`](symbol/month/abbreviated.md), [`defaultDigits`](symbol/month/defaultdigits.md), [`narrow`](symbol/month/narrow.md), [`twoDigits`](symbol/month/twodigits.md), and [`wide`](symbol/month/wide.md).

This example shows a variety of [`Date.FormatStyle.Symbol.Month`](symbol/month.md) format styles applied to a date:

```swift
let meetingDate = Date() // Feb 9, 2021 at 3:00 PM
meetingDate.formatted(Date.FormatStyle().month(.abbreviated)) // Feb
meetingDate.formatted(Date.FormatStyle().month(.narrow)) // F
meetingDate.formatted(Date.FormatStyle().month(.defaultDigits)) // 2
meetingDate.formatted(Date.FormatStyle().month(.twoDigits)) // 02
meetingDate.formatted(Date.FormatStyle().month(.wide)) // February
meetingDate.formatted(Date.FormatStyle().month()) // Feb
```

If you don’t provide a format, the [`abbreviated`](symbol/month/abbreviated.md) static variable is the default format.

For more information about formatting dates, see [`Date.FormatStyle`](../formatstyle.md).

## See Also

### Specifying the Date Format

- [`day(_:)`](day(__)~696d9b.md) — Modifies the date format style to use the specified day format style.
- [`dayOfYear(_:)`](dayofyear(__)~16d53b.md) — Modifies the date format style to use the specified day of the year format style.
- [`era(_:)`](era(__)~b189f1.md) — Modifies the date format style to use the specified era format style.
- [`quarter(_:)`](quarter(__)~335f9b.md) — Modifies the date format style to use the specified quarter format style.
- [`week(_:)`](week(__)~194973.md) — Modifies the date format style to use the specified week format style.
- [`weekday(_:)`](weekday(__)~eb766e.md) — Modifies the date format style to use the specified weekday format style.
- [`year(_:)`](year(__)~1fdd11.md) — Modifies the date format style to use the specified year format style.
- [`Date.FormatStyle.DateStyle`](datestyle.md) — Type that defines date styles varied in length or components included.
