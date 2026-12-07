---
title: "amount"
path: /documentation/healthkit/hkvisionprism/amount
url: https://developer.apple.com/documentation/healthkit/hkvisionprism/amount
kind: property
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# amount

*Instance Property*

The strength of the correction.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
@NSCopying var amount: HKQuantity { get }
```

## Discussion

This is the total correction strength, measured in [`prismDiopter()`](../hkunit/prismdiopter().md) units.

## See Also

### Accessing lens specification data

- [`eye`](eye.md) — A value indicating which eye the correction applies to.
- [`HKVisionEye`](../hkvisioneye.md) — A value that specifies the eye for a vision prescription.
- [`angle`](angle.md) — The orientation of the adjustment.
- [`horizontalAmount`](horizontalamount.md) — The strength of the horizontal correction.
- [`horizontalBase`](horizontalbase.md) — The orientation of the horizontal portion of the correction.
- [`verticalAmount`](verticalamount.md) — The strength of the vertical correction.
- [`verticalBase`](verticalbase.md) — The orientation of the vertical portion of the correction.
- [`HKPrismBase`](../hkprismbase.md) — The orientation of the prism correction, represented by the location of the prism’s base (the thickest part of the prism).
