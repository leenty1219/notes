---
title: "scanInt64(_:)"
path: /documentation/foundation/scanner/scanint64(_:)
url: https://developer.apple.com/documentation/foundation/scanner/scanint64(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# scanInt64(_:)

*Instance Method*

Scans for a long long value from a decimal representation, returning a found value by reference.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func scanInt64(_ result: UnsafeMutablePointer<Int64>?) -> Bool
```

## Parameters

- `result`: Upon return, contains the scanned value. Contains `LLONG_MAX` or `LLONG_MIN` on overflow.

## Return Value

[`true`](../../swift/true.md) if the receiver finds a valid decimal integer representation, otherwise [`false`](../../swift/false.md). Overflow is considered a valid decimal integer representation.

## Discussion

All overflow digits are skipped. Skips past excess digits in the case of overflow, so the receiver’s position is past the entire decimal representation.

Invoke this method with `NULL` as `longLongValue` to simply scan past a long decimal integer representation.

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
- [`scanUnsignedLongLong(_:)`](scanunsignedlonglong(__)~d983de.md) — Scans for an unsigned long long value from a decimal representation, returning a found value by reference.
