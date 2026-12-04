---
title: "defaultDigits"
path: /documentation/foundation/date/formatstyle/symbol/standalonemonth/defaultdigits
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/standalonemonth/defaultdigits
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# defaultDigits

*Type Property*

The custom month format style that shows the minimum number of digits to represent a standalone month.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var defaultDigits: Date.FormatStyle.Symbol.StandaloneMonth { get }
```

## Discussion

This style uses representations like `1` for January and `10` for October.

## See Also

### Modifying a Standalone Month

- [`abbreviated`](abbreviated.md) — The abbreviated representation of a standalone month.
- [`narrow`](narrow.md) — The shortest representation of a standalone month.
- [`twoDigits`](twodigits.md) — The two-digit representation of a standalone month.
- [`wide`](wide.md) — The full representation of a standalone month.
