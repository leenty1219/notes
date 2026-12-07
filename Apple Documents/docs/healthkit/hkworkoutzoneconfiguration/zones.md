---
title: "zones"
path: /documentation/healthkit/hkworkoutzoneconfiguration/zones
url: https://developer.apple.com/documentation/healthkit/hkworkoutzoneconfiguration/zones
kind: property
module: HealthKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# zones

*Instance Property*

A property that contains the workout zones, ordered from lowest to highest threshold.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
let zones: [HKWorkoutZone]
```

## Discussion

Each zone in this array represents a contiguous range within the configuration.

## See Also

### Accessing configuration properties

- [`quantityType`](quantitytype.md) — A property that specifies the quantity type to which the zones apply.
