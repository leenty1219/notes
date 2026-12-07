---
title: "NSConvertSwappedDoubleToHost(_:)"
path: /documentation/foundation/nsconvertswappeddoubletohost(_:)
url: https://developer.apple.com/documentation/foundation/nsconvertswappeddoubletohost(_:)
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSConvertSwappedDoubleToHost(_:)

*Function*

Performs a type conversion.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSConvertSwappedDoubleToHost(_ x: NSSwappedDouble) -> Double
```

## Discussion

Converts the value in `x` to a double value. This function does not actually swap the bytes of `x`. You should not need to call this function directly.

## See Also

### Related Documentation

- [`NSSwapBigDoubleToHost(_:)`](nsswapbigdoubletohost(__)~4c5a85.md) — Swaps the bytes of a number.
- [`NSSwapLittleDoubleToHost(_:)`](nsswaplittledoubletohost(__)~54ab9e.md) — Swaps the bytes of a number.

### Functions

- [`NSConvertHostDoubleToSwapped(_:)`](nsconverthostdoubletoswapped(__)~98ce4f.md) — Performs a type conversion.
- [`NSConvertHostFloatToSwapped(_:)`](nsconverthostfloattoswapped(__)~f49cc8.md) — Performs a type conversion.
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
- [`NSSwapHostFloatToBig(_:)`](nsswaphostfloattobig(__)~33b902.md) — Swaps the bytes of a number.
