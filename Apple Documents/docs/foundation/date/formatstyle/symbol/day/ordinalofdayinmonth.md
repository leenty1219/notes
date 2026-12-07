---
title: "ordinalOfDayInMonth"
path: /documentation/foundation/date/formatstyle/symbol/day/ordinalofdayinmonth
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/day/ordinalofdayinmonth
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# ordinalOfDayInMonth

*Type Property*

Custom format style portraying the ordinal of the day in the month.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var ordinalOfDayInMonth: Date.FormatStyle.Symbol.Day { get }
```

## Discussion

For example, the second Wednesday in July would yield `2`.

## See Also

### Modifying a Day Format

- [`defaultDigits`](defaultdigits.md) — Custom format style portraying the minimum number of digits that represents the numeric day of month.
- [`twoDigits`](twodigits.md) — Custom format style portraying the two-digit numeric day of month, zero-padded if necessary.
- [`julianModified(minimumLength:)`](julianmodified(minimumlength_)~723633.md) — Creates a custom day format style representing the modified Julian day.
