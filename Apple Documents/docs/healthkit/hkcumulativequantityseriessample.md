---
title: "HKCumulativeQuantitySeriesSample"
path: /documentation/healthkit/hkcumulativequantityseriessample
url: https://developer.apple.com/documentation/healthkit/hkcumulativequantityseriessample
kind: class
module: HealthKit
platforms: "iOS 12.0+ (deprecated 13.0), iPadOS 12.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS, visionOS 1.0+ (deprecated 1.0), watchOS 5.0+ (deprecated 6.0)"
---

# HKCumulativeQuantitySeriesSample

*Class*

A sample representing a series of cumulative quantity values.

**Availability:** iOS 12.0+ (deprecated 13.0), iPadOS 12.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS, visionOS 1.0+ (deprecated 1.0), watchOS 5.0+ (deprecated 6.0)

```swift
class HKCumulativeQuantitySeriesSample
```

## Topics

### Accessing Data

- [`sum`](hkcumulativequantityseriessample/sum.md) — The sum of all the quantities in the series.

### Specifying Predicate Key Paths

- [`HKPredicateKeyPathSum`](hkpredicatekeypathsum.md) — The key path for accessing the sum of a quantity series inside a predicate format string.

## Relationships

### Inherits From

- [`HKCumulativeQuantitySample`](hkcumulativequantitysample.md) — A sample that represents a cumulative quantity.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Related Documentation

- [`HKQuantitySeriesSampleQuery`](hkquantityseriessamplequery.md) — A query that accesses the series data associated with a quantity sample.
