---
title: "source"
path: /documentation/healthkit/hkworkoutzoneconfiguration/source-swift.property
url: https://developer.apple.com/documentation/healthkit/hkworkoutzoneconfiguration/source-swift.property
kind: property
module: HealthKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# source

*Instance Property*

A property that identifies the origin of this zone configuration.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
let source: HKWorkoutZoneConfiguration.Source
```

## Mentioned in

- [Accessing workout zone data](../accessing-workout-zone-data.md)

## Discussion

The source indicates whether the system generated the zones automatically, the person configured them manually in Health Settings, or an app provided them for a specific workout.

## See Also

### Identifying the configuration source

- [`HKWorkoutZoneConfiguration.Source`](source-swift.enum.md) — An enumeration that identifies the origin of the zone configuration.
