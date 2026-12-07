---
title: "roundingMode()"
path: /documentation/foundation/nsdecimalnumberbehaviors/roundingmode()
url: https://developer.apple.com/documentation/foundation/nsdecimalnumberbehaviors/roundingmode()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# roundingMode()

*Instance Method*

Returns the way that `NSDecimalNumber`’s `decimalNumberBy...` methods round their return values.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func roundingMode() -> NSDecimalNumber.RoundingMode
```

## Return Value

Returns the current rounding mode. See [`NSDecimalNumber.RoundingMode`](../nsdecimalnumber/roundingmode.md) for possible values.

## See Also

### Related Documentation

- [Number and Value Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/NumbersandValues/NumbersandValues.html#//apple_ref/doc/uid/10000038i)

### Rounding

- [`scale()`](scale().md) — Returns the number of digits allowed after the decimal separator.
