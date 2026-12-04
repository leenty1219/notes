---
title: "minute(_:)"
path: /documentation/foundation/date/formatstyle/minute(_:)
url: https://developer.apple.com/documentation/foundation/date/formatstyle/minute(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# minute(_:)

*Instance Method*

Modifies the date format style to use the specified minute format style.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func minute(_ format: Date.FormatStyle.Symbol.Minute = .defaultDigits) -> Date.FormatStyle
```

## Parameters

- `format`: The minute format style applied to the date format style.

## Return Value

A date format style modified to include the specified minute style.

## Discussion

Values of [`Date.FormatStyle.Symbol.Minute`](symbol/minute.md) are [`defaultDigits`](symbol/minute/defaultdigits.md) and [`twoDigits`](symbol/minute/twodigits.md).

This example shows a variety of [`Date.FormatStyle.Symbol.Minute`](symbol/minute.md) format styles applied to a date:

```swift
let meetingDate = Date() // Feb 9, 2021 at 3:05 PM
meetingDate.formatted(Date.FormatStyle().minute(.defaultDigits)) // 5
meetingDate.formatted(Date.FormatStyle().minute(.twoDigits)) // 05
meetingDate.formatted(Date.FormatStyle().minute()) // 5
```

If you don’t provide a format, the [`defaultDigits`](symbol/minute/defaultdigits.md) static variable is the default format.

For more information about formatting dates, see [`Date.FormatStyle`](../formatstyle.md).

## See Also

### Specifying the Time Format

- [`hour(_:)`](hour(__)~29ee5f.md) — Modifies the date format style to use the specified hour format style.
- [`second(_:)`](second(__)~079b20.md) — Modifies the date format style to use the specified second format style.
- [`secondFraction(_:)`](secondfraction(__)~83e420.md) — Modifies the date format style to use the specified second fraction format style.
- [`timeZone(_:)`](timezone(__)~709003.md) — Modifies the date format style to use the specified time zone format style.
- [`Date.FormatStyle.TimeStyle`](timestyle.md) — Type that defines time styles varied in length or components included.
