---
title: "verticalAmount"
path: /documentation/healthkit/hkvisionprism/verticalamount
url: https://developer.apple.com/documentation/healthkit/hkvisionprism/verticalamount
kind: property
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# verticalAmount

*Instance Property*

The strength of the vertical correction.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
@NSCopying var verticalAmount: HKQuantity { get }
```

## Discussion

This parameter holds the vertical component of the prescriptions correction, measured in [`prismDiopter()`](../hkunit/prismdiopter().md) units.

## See Also

### Accessing lens specification data

- [`eye`](eye.md) — A value indicating which eye the correction applies to.
- [`HKVisionEye`](../hkvisioneye.md) — A value that specifies the eye for a vision prescription.
- [`amount`](amount.md) — The strength of the correction.
- [`angle`](angle.md) — The orientation of the adjustment.
- [`horizontalAmount`](horizontalamount.md) — The strength of the horizontal correction.
- [`horizontalBase`](horizontalbase.md) — The orientation of the horizontal portion of the correction.
- [`verticalBase`](verticalbase.md) — The orientation of the vertical portion of the correction.
- [`HKPrismBase`](../hkprismbase.md) — The orientation of the prism correction, represented by the location of the prism’s base (the thickest part of the prism).
