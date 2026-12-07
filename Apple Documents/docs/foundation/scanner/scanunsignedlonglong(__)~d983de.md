---
title: "scanUnsignedLongLong(_:)"
path: /documentation/foundation/scanner/scanunsignedlonglong(_:)
url: https://developer.apple.com/documentation/foundation/scanner/scanunsignedlonglong(_:)
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# scanUnsignedLongLong(_:)

*Instance Method*

Scans for an unsigned long long value from a decimal representation, returning a found value by reference.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func scanUnsignedLongLong(_ result: UnsafeMutablePointer<UInt64>?) -> Bool
```

## Parameters

- `result`: Upon return, contains the scanned value. Contains `ULLONG_MAX` on overflow.

## Return Value

[`true`](../../swift/true.md) if the receiver finds a valid decimal integer representation, otherwise [`false`](../../swift/false.md). Overflow is considered a valid decimal integer representation.

## Discussion

All overflow digits are skipped. Skips past excess digits in the case of overflow, so the receiver’s position is past the entire decimal representation.

Invoke this method with `NULL` as `unsignedLongLongValue` to simply scan past an unsigned long decimal integer representation.

## See Also

### Scanning Numeric Values

- [`scanDecimal(_:)`](scandecimal(__)~7b3db4.md) — Scans for an `NSDecimal` value, returning a found value by reference. *(deprecated)*
- [`scanDouble(_:)`](scandouble(__)~8ef4e3.md) — Scans for a double value, returning a found value by reference. *(deprecated)*
- [`scanFloat(_:)`](scanfloat(__)~e5f815.md) — Scans for a float value, returning a found value by reference. *(deprecated)*
- [`scanHexDouble(_:)`](scanhexdouble(__)~492d3f.md) — Scans for a double value from a hexadecimal representation, returning a found value by reference.
- [`scanHexFloat(_:)`](scanhexfloat(__)~757bf9.md) — Scans for a double value from a hexadecimal representation, returning a found value by reference.
- [`scanHexInt32(_:)`](scanhexint32(__)~bd09d1.md) — Scans for an unsigned value from a hexadecimal representation, returning a found value by reference. *(deprecated)*
- [`scanHexInt64(_:)`](scanhexint64(__)~5512eb.md) — Scans for a long long value from a hexadecimal representation, returning a found value by reference.
- [`scanInt(_:)`](scanint(__)~b1b18f.md) — Scans for an NSInteger value from a decimal representation, returning a found value by reference
- [`scanInt32(_:)`](scanint32(__)~19e7ea.md) — Scans for an int value from a decimal representation, returning a found value by reference. *(deprecated)*
- [`scanInt64(_:)`](scanint64(__)~dfcf81.md) — Scans for a long long value from a decimal representation, returning a found value by reference.
