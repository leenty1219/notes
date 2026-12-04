---
title: "twoDigits"
path: /documentation/foundation/date/formatstyle/symbol/yearforweekofyear/twodigits
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/yearforweekofyear/twodigits
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# twoDigits

*Type Property*

The custom format style that represents the two-digit numeric year in week-of-year calendars, zero-padded or truncated if necessary.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var twoDigits: Date.FormatStyle.Symbol.YearForWeekOfYear { get }
```

## See Also

### Modifying a Year for Week-of-Year

- [`defaultDigits`](defaultdigits.md) — Custom week of the year format style showing the minimum number of digits that represents the year in week-of-year calendars.
- [`padded(_:)`](padded(__)~cd62e0.md) — Returns a custom format style that represents the three or more digits of the year in week-of-year calendars, zero-padded if necessary.
