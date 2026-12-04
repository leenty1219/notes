---
title: "CMTimeRoundingMethod.roundAwayFromZero"
path: /documentation/coremedia/cmtimeroundingmethod/roundawayfromzero
url: https://developer.apple.com/documentation/coremedia/cmtimeroundingmethod/roundawayfromzero
kind: case
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeRoundingMethod.roundAwayFromZero

*Case*

Rounds away from zero.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
case roundAwayFromZero
```

## Discussion

This method rounds away from zero if the absolute value of the fraction is greater than `0`.

## See Also

### Rounding Methods

- [`CMTimeRoundingMethod.roundHalfAwayFromZero`](roundhalfawayfromzero.md) — Rounds half away from zero.
- [`CMTimeRoundingMethod.roundTowardZero`](roundtowardzero.md) — Rounds toward zero.
- [`CMTimeRoundingMethod.quickTime`](quicktime.md) — Rounds using the QuickTime method.
- [`CMTimeRoundingMethod.roundTowardPositiveInfinity`](roundtowardpositiveinfinity.md) — Rounds toward positive infinity.
- [`CMTimeRoundingMethod.roundTowardNegativeInfinity`](roundtowardnegativeinfinity.md) — Rounds toward negative infinity.
