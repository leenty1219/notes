---
title: "omitted"
path: /documentation/foundation/date/formatstyle/datestyle/omitted
url: https://developer.apple.com/documentation/foundation/date/formatstyle/datestyle/omitted
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# omitted

*Type Property*

A date style with no date-related components represented.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static let omitted: Date.FormatStyle.DateStyle
```

## Discussion

If both the date style and time style are set to `omitted`, the date is represented using the default style of `abbreviated`.

## See Also

### Modifying a Date Style

- [`abbreviated`](abbreviated.md) — A date style with some components abbreviated for space-constrained applications.
- [`complete`](complete.md) — A date style with all components represented.
- [`long`](long.md) — A lengthened date style with the full month, day of month, and year components represented.
- [`numeric`](numeric.md) — A date style with the month, day of month, and year components represented as numeric values.
