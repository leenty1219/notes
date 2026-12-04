---
title: "weekday(_:)"
path: /documentation/foundation/date/formatstyle/weekday(_:)
url: https://developer.apple.com/documentation/foundation/date/formatstyle/weekday(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# weekday(_:)

*Instance Method*

Modifies the date format style to use the specified weekday format style.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func weekday(_ format: Date.FormatStyle.Symbol.Weekday = .abbreviated) -> Date.FormatStyle
```

## Parameters

- `format`: The weekday format style applied to the date format style.

## Return Value

A date format style modified to include the specified week format style.

## Discussion

Possible values of [`Date.FormatStyle.Symbol.Weekday`](symbol/weekday.md) include [`abbreviated`](symbol/weekday/abbreviated.md), [`narrow`](symbol/weekday/narrow.md), [`oneDigit`](symbol/weekday/onedigit.md), [`short`](symbol/weekday/short.md), [`twoDigits`](symbol/weekday/twodigits.md), and [`wide`](symbol/weekday/wide.md).

## See Also

### Specifying the Date Format

- [`day(_:)`](day(__)~696d9b.md) — Modifies the date format style to use the specified day format style.
- [`dayOfYear(_:)`](dayofyear(__)~16d53b.md) — Modifies the date format style to use the specified day of the year format style.
- [`era(_:)`](era(__)~b189f1.md) — Modifies the date format style to use the specified era format style.
- [`month(_:)`](month(__)~fd0916.md) — Modifies the date format style to use the specified month format style.
- [`quarter(_:)`](quarter(__)~335f9b.md) — Modifies the date format style to use the specified quarter format style.
- [`week(_:)`](week(__)~194973.md) — Modifies the date format style to use the specified week format style.
- [`year(_:)`](year(__)~1fdd11.md) — Modifies the date format style to use the specified year format style.
- [`Date.FormatStyle.DateStyle`](datestyle.md) — Type that defines date styles varied in length or components included.
