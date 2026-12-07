---
title: "scanHexDouble(_:)"
path: /documentation/foundation/scanner/scanhexdouble(_:)
url: https://developer.apple.com/documentation/foundation/scanner/scanhexdouble(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# scanHexDouble(_:)

*Instance Method*

Scans for a double value from a hexadecimal representation, returning a found value by reference.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func scanHexDouble(_ result: UnsafeMutablePointer<Double>?) -> Bool
```

## Parameters

- `result`: Upon return, contains the scanned value. Contains `HUGE_VAL` or `–HUGE_VAL` on overflow, or `0.0` on underflow.

## Return Value

[`true`](../../swift/true.md) if the receiver finds a valid double-point representation, otherwise [`false`](../../swift/false.md). Overflow or underflow are both considered valid floating-point representations.

## Discussion

This corresponds to `%a` or `%A` formatting. The hexadecimal double representation must be preceded by `0x` or `0X`.

Skips past excess digits in the case of overflow, so the scanner’s position is past the entire floating-point representation.

Invoke this method with `NULL` as `result` to simply scan past a hexadecimal double representation.

## See Also

### Scanning Numeric Values

- [`scanDecimal(_:)`](scandecimal(__)~7b3db4.md) — Scans for an `NSDecimal` value, returning a found value by reference. *(deprecated)*
- [`scanDouble(_:)`](scandouble(__)~8ef4e3.md) — Scans for a double value, returning a found value by reference. *(deprecated)*
- [`scanFloat(_:)`](scanfloat(__)~e5f815.md) — Scans for a float value, returning a found value by reference. *(deprecated)*
- [`scanHexFloat(_:)`](scanhexfloat(__)~757bf9.md) — Scans for a double value from a hexadecimal representation, returning a found value by reference.
- [`scanHexInt32(_:)`](scanhexint32(__)~bd09d1.md) — Scans for an unsigned value from a hexadecimal representation, returning a found value by reference. *(deprecated)*
- [`scanHexInt64(_:)`](scanhexint64(__)~5512eb.md) — Scans for a long long value from a hexadecimal representation, returning a found value by reference.
- [`scanInt(_:)`](scanint(__)~b1b18f.md) — Scans for an NSInteger value from a decimal representation, returning a found value by reference
- [`scanInt32(_:)`](scanint32(__)~19e7ea.md) — Scans for an int value from a decimal representation, returning a found value by reference. *(deprecated)*
- [`scanInt64(_:)`](scanint64(__)~dfcf81.md) — Scans for a long long value from a decimal representation, returning a found value by reference.
- [`scanUnsignedLongLong(_:)`](scanunsignedlonglong(__)~d983de.md) — Scans for an unsigned long long value from a decimal representation, returning a found value by reference.
