---
title: "cylinder"
path: /documentation/healthkit/hklensspecification/cylinder
url: https://developer.apple.com/documentation/healthkit/hklensspecification/cylinder
kind: property
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# cylinder

*Instance Property*

Part of the correction for astigmatism that measures the strength of the correction.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
@NSCopying var cylinder: HKQuantity? { get }
```

## Discussion

This quantity measures the strength of the correction in [`diopter()`](../hkunit/diopter().md) units. The range is -3.0 to 3.0.

## See Also

### Accessing lens specification data

- [`sphere`](sphere.md) — The correction for farsightedness.
- [`axis`](axis.md) — Part of the correction for astigmatism that measures the orientation fo the correction.
- [`addPower`](addpower.md) — The correction for nearsightedness.
