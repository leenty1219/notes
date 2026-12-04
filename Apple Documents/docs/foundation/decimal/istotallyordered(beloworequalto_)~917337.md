---
title: "isTotallyOrdered(belowOrEqualTo:)"
path: /documentation/foundation/decimal/istotallyordered(beloworequalto:)
url: https://developer.apple.com/documentation/foundation/decimal/istotallyordered(beloworequalto:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isTotallyOrdered(belowOrEqualTo:)

*Instance Method*

Returns a Boolean value indicating whether this instance should precede the given value in an ascending sort.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func isTotallyOrdered(belowOrEqualTo other: Decimal) -> Bool
```

## See Also

### Comparing decimals

- [`isEqual(to:)`](isequal(to_)~36f94a.md) — Indicates whether this decimal is equal to the specified one.
- [`isLess(than:)`](isless(than_)~6bf992.md) — Indicates whether this decimal is less than the specified one.
- [`isLessThanOrEqualTo(_:)`](islessthanorequalto(__)~389129.md) — Indicates whether this decimal is less than or equal to the specified one.
- [`distance(to:)`](distance(to_)~55ea9d.md) — Returns the distance from this value to the specified value.
- [`advanced(by:)`](advanced(by_)~eca6cf.md) — Returns a new value advanced by the given distance.
- [`NSDecimalCompare(_:_:)`](../nsdecimalcompare(____)~be1f9d.md) — Compares two decimal values.
