---
title: "addPower"
path: /documentation/healthkit/hklensspecification/addpower
url: https://developer.apple.com/documentation/healthkit/hklensspecification/addpower
kind: property
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# addPower

*Instance Property*

The correction for nearsightedness.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
@NSCopying var addPower: HKQuantity? { get }
```

## Discussion

This quantity uses [`diopter()`](../hkunit/diopter().md) units. The range is from 0.25 to 2.5. The right and left eyes should have the same value.

## See Also

### Accessing lens specification data

- [`sphere`](sphere.md) — The correction for farsightedness.
- [`cylinder`](cylinder.md) — Part of the correction for astigmatism that measures the strength of the correction.
- [`axis`](axis.md) — Part of the correction for astigmatism that measures the orientation fo the correction.
