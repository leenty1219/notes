---
title: "narrow"
path: /documentation/foundation/date/formatstyle/symbol/month/narrow
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/month/narrow
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# narrow

*Type Property*

The shortest representation of a month.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var narrow: Date.FormatStyle.Symbol.Month { get }
```

## Discussion

This custom format style conveys the shortest representation of a month. For example, it may represent September as `S`.

## See Also

### Modifying a Month

- [`abbreviated`](abbreviated.md) — The abbreviated representation of a month.
- [`defaultDigits`](defaultdigits.md) — Custom month format style showing the minimum number of digits that represents the numeric month.
- [`twoDigits`](twodigits.md) — The custom month format style that uses two digits to represent the numeric month.
- [`wide`](wide.md) — The full representation of a month.
