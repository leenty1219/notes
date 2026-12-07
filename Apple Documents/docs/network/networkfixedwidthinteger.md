---
title: "NetworkFixedWidthInteger"
path: /documentation/network/networkfixedwidthinteger
url: https://developer.apple.com/documentation/network/networkfixedwidthinteger
kind: protocol
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# NetworkFixedWidthInteger

*Protocol*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
protocol NetworkFixedWidthInteger : FixedWidthInteger
```

## Topics

### Initializers

- [`init(bigEndian:)`](networkfixedwidthinteger/init(bigendian_)~ecb74e.md) — Creates an integer from its big-endian representation, changing the byte order if necessary.

### Instance Properties

- [`bigEndian`](networkfixedwidthinteger/bigendian.md) — The big-endian representation of this integer.

## Relationships

### Inherits From

- [`AdditiveArithmetic`](../swift/additivearithmetic.md) — A type with values that support addition and subtraction.
- [`BinaryInteger`](../swift/binaryinteger.md) — An integer type with a binary representation.
- [`Comparable`](../swift/comparable.md) — A type that can be compared using the relational operators `<`, `<=`, `>=`, and `>`.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByIntegerLiteral`](../swift/expressiblebyintegerliteral.md) — A type that can be initialized with an integer literal.
- [`FixedWidthInteger`](../swift/fixedwidthinteger.md) — An integer type that uses a fixed size for every instance.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`LosslessStringConvertible`](../swift/losslessstringconvertible.md) — A type that can be represented as a string in a lossless, unambiguous way.
- [`Numeric`](../swift/numeric.md) — A type with values that support multiplication.
- [`Strideable`](../swift/strideable.md) — A type representing continuous, one-dimensional values that can be offset and measured.
