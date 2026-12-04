---
title: "NSDecimalCompare(_:_:)"
path: /documentation/foundation/nsdecimalcompare(_:_:)
url: https://developer.apple.com/documentation/foundation/nsdecimalcompare(_:_:)
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSDecimalCompare(_:_:)

*Function*

Compares two decimal values.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSDecimalCompare(_ leftOperand: UnsafePointer<Decimal>, _ rightOperand: UnsafePointer<Decimal>) -> ComparisonResult
```

## Return Value

`NSOrderedDescending` if `leftOperand` is bigger than `rightOperand`; `NSOrderedAscending` if `rightOperand` is bigger than `leftOperand`; or `NSOrderedSame` if the two operands are equal.

## Discussion

For more information, see [Number and Value Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/NumbersandValues/NumbersandValues.html#//apple_ref/doc/uid/10000038i).

## See Also

### Comparing decimals

- [`isEqual(to:)`](decimal/isequal(to_)~36f94a.md) — Indicates whether this decimal is equal to the specified one.
- [`isLess(than:)`](decimal/isless(than_)~6bf992.md) — Indicates whether this decimal is less than the specified one.
- [`isLessThanOrEqualTo(_:)`](decimal/islessthanorequalto(__)~389129.md) — Indicates whether this decimal is less than or equal to the specified one.
- [`isTotallyOrdered(belowOrEqualTo:)`](decimal/istotallyordered(beloworequalto_)~917337.md) — Returns a Boolean value indicating whether this instance should precede the given value in an ascending sort.
- [`distance(to:)`](decimal/distance(to_)~55ea9d.md) — Returns the distance from this value to the specified value.
- [`advanced(by:)`](decimal/advanced(by_)~eca6cf.md) — Returns a new value advanced by the given distance.
