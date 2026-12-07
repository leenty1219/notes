---
title: "defaultDigits"
path: /documentation/foundation/date/formatstyle/symbol/yearforweekofyear/defaultdigits
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/yearforweekofyear/defaultdigits
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# defaultDigits

*Type Property*

Custom week of the year format style showing the minimum number of digits that represents the year in week-of-year calendars.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var defaultDigits: Date.FormatStyle.Symbol.YearForWeekOfYear { get }
```

## Discussion

This represents week-of-year values like `1` or `18`.

## See Also

### Modifying a Year for Week-of-Year

- [`twoDigits`](twodigits.md) — The custom format style that represents the two-digit numeric year in week-of-year calendars, zero-padded or truncated if necessary.
- [`padded(_:)`](padded(__)~cd62e0.md) — Returns a custom format style that represents the three or more digits of the year in week-of-year calendars, zero-padded if necessary.
