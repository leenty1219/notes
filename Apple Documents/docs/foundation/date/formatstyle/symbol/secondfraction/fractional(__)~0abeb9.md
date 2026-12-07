---
title: "fractional(_:)"
path: /documentation/foundation/date/formatstyle/symbol/secondfraction/fractional(_:)
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/secondfraction/fractional(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# fractional(_:)

*Type Method*

Creates a custom format style representing the fractional seconds component of a date.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func fractional(_ val: Int) -> Date.FormatStyle.Symbol.SecondFraction
```

## Parameters

- `val`: Length of the string representation of the fractional seconds component.

## Return Value

Returns the numerical representation of the fractional component of the second.

## See Also

### Modifying a Second Fraction

- [`milliseconds(_:)`](milliseconds(__)~16f23a.md) — Creates a custom format style representing the milliseconds elapsed in a day.
