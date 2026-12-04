---
title: "defaultDigits"
path: /documentation/foundation/date/formatstyle/symbol/day/defaultdigits
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/day/defaultdigits
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# defaultDigits

*Type Property*

Custom format style portraying the minimum number of digits that represents the numeric day of month.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var defaultDigits: Date.FormatStyle.Symbol.Day { get }
```

## Discussion

This style produces `1` for the  first day of the month and `18` for the eighteenth. To force two-digit display in all cases, use [`twoDigits`](twodigits.md).

## See Also

### Modifying a Day Format

- [`ordinalOfDayInMonth`](ordinalofdayinmonth.md) — Custom format style portraying the ordinal of the day in the month.
- [`twoDigits`](twodigits.md) — Custom format style portraying the two-digit numeric day of month, zero-padded if necessary.
- [`julianModified(minimumLength:)`](julianmodified(minimumlength_)~723633.md) — Creates a custom day format style representing the modified Julian day.
