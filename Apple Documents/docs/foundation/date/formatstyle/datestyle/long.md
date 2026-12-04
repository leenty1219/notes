---
title: "long"
path: /documentation/foundation/date/formatstyle/datestyle/long
url: https://developer.apple.com/documentation/foundation/date/formatstyle/datestyle/long
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# long

*Type Property*

A lengthened date style with the full month, day of month, and year components represented.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static let long: Date.FormatStyle.DateStyle
```

## Discussion

A `long` date style represents the full date without the day of week in the format. For example, `October 17, 2020`.

## See Also

### Modifying a Date Style

- [`abbreviated`](abbreviated.md) — A date style with some components abbreviated for space-constrained applications.
- [`complete`](complete.md) — A date style with all components represented.
- [`numeric`](numeric.md) — A date style with the month, day of month, and year components represented as numeric values.
- [`omitted`](omitted.md) — A date style with no date-related components represented.
