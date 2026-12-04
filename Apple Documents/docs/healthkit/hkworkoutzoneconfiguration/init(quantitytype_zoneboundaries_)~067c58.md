---
title: "init(quantityType:zoneBoundaries:)"
path: /documentation/healthkit/hkworkoutzoneconfiguration/init(quantitytype:zoneboundaries:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutzoneconfiguration/init(quantitytype:zoneboundaries:)
kind: init
module: HealthKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# init(quantityType:zoneBoundaries:)

*Initializer*

Initializes a zone configuration from zone boundaries for the specified quantity type.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
init(quantityType: HKQuantityType, zoneBoundaries: [HKQuantity]) throws
```

## Parameters

- `quantityType`: The quantity type to which these zones apply.
- `zoneBoundaries`: An array of quantities that represent the upper boundaries of each zone, ordered from lowest to highest. The first zone has no lower bound, and the last zone has no upper bound.

## Return Value

A zone configuration with `source` set to `.app`.

## Discussion

The system creates the individual zones based on the boundaries you provide. This method ensures that zones are contiguous and nonoverlapping. Call this method before calling [`setCustomZoneConfiguration(_:for:)`](../hkworkoutbuilder/setcustomzoneconfiguration(__for_)~da58c6.md) to apply custom zones to a workout.
