---
title: "NSSwapHostShortToLittle(_:)"
path: /documentation/foundation/nsswaphostshorttolittle(_:)
url: https://developer.apple.com/documentation/foundation/nsswaphostshorttolittle(_:)
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSSwapHostShortToLittle(_:)

*Function*

Swaps the bytes of a number.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSSwapHostShortToLittle(_ x: UInt16) -> UInt16
```

## Discussion

Converts the value in `x`, specified in the current endian format, to little-endian format and returns the resulting value. If it is necessary to swap the bytes, this function calls [`NSSwapShort(_:)`](nsswapshort(__)~eed7f3.md) to perform the swap.

## See Also

### Related Documentation

- [`NSSwapLittleShortToHost(_:)`](nsswaplittleshorttohost(__)~dcb7bf.md) — Swaps the bytes of a number.
- [`NSSwapHostShortToBig(_:)`](nsswaphostshorttobig(__)~7ca656.md) — Swaps the bytes of a number.

### Functions

- [`NSConvertHostDoubleToSwapped(_:)`](nsconverthostdoubletoswapped(__)~98ce4f.md) — Performs a type conversion.
- [`NSConvertHostFloatToSwapped(_:)`](nsconverthostfloattoswapped(__)~f49cc8.md) — Performs a type conversion.
- [`NSConvertSwappedDoubleToHost(_:)`](nsconvertswappeddoubletohost(__)~cfa206.md) — Performs a type conversion.
- [`NSConvertSwappedFloatToHost(_:)`](nsconvertswappedfloattohost(__)~9e2898.md) — Performs a type conversion.
- [`NSHostByteOrder()`](nshostbyteorder().md) — Returns the endian format.
- [`NSSwapBigDoubleToHost(_:)`](nsswapbigdoubletohost(__)~4c5a85.md) — Swaps the bytes of a number.
- [`NSSwapBigFloatToHost(_:)`](nsswapbigfloattohost(__)~27495b.md) — Swaps the bytes of a number.
- [`NSSwapBigIntToHost(_:)`](nsswapbiginttohost(__)~06334c.md) — Swaps the bytes of a number.
- [`NSSwapBigLongLongToHost(_:)`](nsswapbiglonglongtohost(__)~c8b164.md) — Swaps the bytes of a number.
- [`NSSwapBigLongToHost(_:)`](nsswapbiglongtohost(__)~e92ca7.md) — Swaps the bytes of a number.
- [`NSSwapBigShortToHost(_:)`](nsswapbigshorttohost(__)~52617e.md) — Swaps the bytes of a number.
- [`NSSwapDouble(_:)`](nsswapdouble(__)~74a784.md) — Swaps the bytes of a number.
- [`NSSwapFloat(_:)`](nsswapfloat(__)~5d3447.md) — Swaps the bytes of a number.
- [`NSSwapHostDoubleToBig(_:)`](nsswaphostdoubletobig(__)~5c58ab.md) — Swaps the bytes of a number.
- [`NSSwapHostDoubleToLittle(_:)`](nsswaphostdoubletolittle(__)~090e68.md) — Swaps the bytes of a number.
