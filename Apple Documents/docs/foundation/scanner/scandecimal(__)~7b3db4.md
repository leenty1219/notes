---
title: "scanDecimal(_:)"
path: /documentation/foundation/scanner/scandecimal(_:)
url: https://developer.apple.com/documentation/foundation/scanner/scandecimal(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 13.0), iPadOS 2.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.15), tvOS 9.0+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 27.0)"
---

# scanDecimal(_:)

*Instance Method*

Scans for an `NSDecimal` value, returning a found value by reference.

**Availability:** iOS 2.0+ (deprecated 13.0), iPadOS 2.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.15), tvOS 9.0+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 27.0)

```swift
func scanDecimal(_ dcm: UnsafeMutablePointer<Decimal>?) -> Bool
```

## Parameters

- `dcm`: Upon return, contains the scanned value. See the [`NSDecimalNumber`](../nsdecimalnumber.md) class specification for more information about `NSDecimal` values.

## Return Value

[`true`](../../swift/true.md) if the receiver finds a valid `NSDecimal` representation, otherwise [`false`](../../swift/false.md).

## Discussion

Invoke this method with `NULL` as `decimalValue` to simply scan past an `NSDecimal` representation.

## See Also

### Scanning Numeric Values

- [`scanDouble(_:)`](scandouble(__)~8ef4e3.md) — Scans for a double value, returning a found value by reference. *(deprecated)*
- [`scanFloat(_:)`](scanfloat(__)~e5f815.md) — Scans for a float value, returning a found value by reference. *(deprecated)*
- [`scanHexDouble(_:)`](scanhexdouble(__)~492d3f.md) — Scans for a double value from a hexadecimal representation, returning a found value by reference.
- [`scanHexFloat(_:)`](scanhexfloat(__)~757bf9.md) — Scans for a double value from a hexadecimal representation, returning a found value by reference.
- [`scanHexInt32(_:)`](scanhexint32(__)~bd09d1.md) — Scans for an unsigned value from a hexadecimal representation, returning a found value by reference. *(deprecated)*
- [`scanHexInt64(_:)`](scanhexint64(__)~5512eb.md) — Scans for a long long value from a hexadecimal representation, returning a found value by reference.
- [`scanInt(_:)`](scanint(__)~b1b18f.md) — Scans for an NSInteger value from a decimal representation, returning a found value by reference
- [`scanInt32(_:)`](scanint32(__)~19e7ea.md) — Scans for an int value from a decimal representation, returning a found value by reference. *(deprecated)*
- [`scanInt64(_:)`](scanint64(__)~dfcf81.md) — Scans for a long long value from a decimal representation, returning a found value by reference.
- [`scanUnsignedLongLong(_:)`](scanunsignedlonglong(__)~d983de.md) — Scans for an unsigned long long value from a decimal representation, returning a found value by reference.
