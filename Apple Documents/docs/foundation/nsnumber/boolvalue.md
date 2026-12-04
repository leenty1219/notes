---
title: "boolValue"
path: /documentation/foundation/nsnumber/boolvalue
url: https://developer.apple.com/documentation/foundation/nsnumber/boolvalue
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# boolValue

*Instance Property*

The number object’s value expressed as a Boolean value.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var boolValue: Bool { get }
```

## Discussion

A `0` value always means [`false`](../../swift/false.md), and any nonzero value is interpreted as [`true`](../../swift/true.md).

## See Also

### Accessing Numeric Values

- [`int8Value`](int8value.md) — The number object’s value expressed as a `char`.
- [`decimalValue`](decimalvalue.md) — The number object’s value expressed as an [`Decimal`](../decimal.md) structure.
- [`doubleValue`](doublevalue.md) — The number object’s value expressed as a `double`, converted as necessary.
- [`floatValue`](floatvalue.md) — The number object’s value expressed as a `float`, converted as necessary.
- [`int32Value`](int32value.md) — The number object’s value expressed as an `int`, converted as necessary.
- [`intValue`](intvalue-95zzp.md) — The number object’s value expressed as an `NSInteger` object, converted as necessary.
- [`int64Value`](int64value.md) — The number object’s value expressed as a `long long`, converted as necessary.
- [`int16Value`](int16value.md) — The number object’s value expressed as a `short`, converted as necessary.
- [`uint8Value`](uint8value.md) — The number object’s value expressed as an unsigned `char`, converted as necessary.
- [`uintValue`](uintvalue.md) — The number object’s value expressed as an `NSUInteger` object, converted as necessary.
- [`uint32Value`](uint32value.md) — The number object’s value expressed as an unsigned `int`, converted as necessary.
- [`uint64Value`](uint64value.md) — The number object’s value expressed as an unsigned `long long`, converted as necessary.
- [`uint16Value`](uint16value.md) — The number object’s value expressed as an unsigned `short`, converted as necessary.
