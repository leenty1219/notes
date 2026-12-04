---
title: "quantityType"
path: /documentation/healthkit/hkworkoutzoneconfiguration/quantitytype
url: https://developer.apple.com/documentation/healthkit/hkworkoutzoneconfiguration/quantitytype
kind: property
module: HealthKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# quantityType

*Instance Property*

A property that specifies the quantity type to which the zones apply.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
var quantityType: HKQuantityType { get }
```

## Discussion

Workout zones support the heart rate and cycling power quantity types.

## See Also

### Accessing configuration properties

- [`zones`](zones.md) — A property that contains the workout zones, ordered from lowest to highest threshold.
