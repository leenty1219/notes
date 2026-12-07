---
title: "sphere"
path: /documentation/healthkit/hklensspecification/sphere
url: https://developer.apple.com/documentation/healthkit/hklensspecification/sphere
kind: property
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# sphere

*Instance Property*

The correction for farsightedness.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
@NSCopying var sphere: HKQuantity { get }
```

## Discussion

This quantity uses [`diopter()`](../hkunit/diopter().md) units. The range is -10.5 to +6.5.

## See Also

### Accessing lens specification data

- [`cylinder`](cylinder.md) — Part of the correction for astigmatism that measures the strength of the correction.
- [`axis`](axis.md) — Part of the correction for astigmatism that measures the orientation fo the correction.
- [`addPower`](addpower.md) — The correction for nearsightedness.
