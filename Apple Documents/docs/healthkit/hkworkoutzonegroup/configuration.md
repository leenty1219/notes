---
title: "configuration"
path: /documentation/healthkit/hkworkoutzonegroup/configuration
url: https://developer.apple.com/documentation/healthkit/hkworkoutzonegroup/configuration
kind: property
module: HealthKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# configuration

*Instance Property*

A property that specifies the zone configuration that defines the zones for this group.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
let configuration: HKWorkoutZoneConfiguration
```

## Discussion

This configuration identifies the source of the zones and contains the zone definitions that the system uses to calculate durations.

## See Also

### Accessing group properties

- [`zoneDurations`](zonedurations.md) — A property that contains the time spent in each zone, ordered from lowest to highest threshold.
