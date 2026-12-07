---
title: "zoneDurations"
path: /documentation/healthkit/hkworkoutzonegroup/zonedurations
url: https://developer.apple.com/documentation/healthkit/hkworkoutzonegroup/zonedurations
kind: property
module: HealthKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# zoneDurations

*Instance Property*

A property that contains the time spent in each zone, ordered from lowest to highest threshold.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
let zoneDurations: [HKWorkoutZoneDuration]
```

## Discussion

Each element in this array corresponds to a zone in the group’s configuration and specifies the duration in seconds.

## See Also

### Accessing group properties

- [`configuration`](configuration.md) — A property that specifies the zone configuration that defines the zones for this group.
