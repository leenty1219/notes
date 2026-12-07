---
title: "axis"
path: /documentation/healthkit/hklensspecification/axis
url: https://developer.apple.com/documentation/healthkit/hklensspecification/axis
kind: property
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# axis

*Instance Property*

Part of the correction for astigmatism that measures the orientation fo the correction.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
@NSCopying var axis: HKQuantity? { get }
```

## Discussion

This quantity measures the orientation of the correction in [`degreeAngle()`](../hkunit/degreeangle().md) units.

## See Also

### Accessing lens specification data

- [`sphere`](sphere.md) — The correction for farsightedness.
- [`cylinder`](cylinder.md) — Part of the correction for astigmatism that measures the strength of the correction.
- [`addPower`](addpower.md) — The correction for nearsightedness.
