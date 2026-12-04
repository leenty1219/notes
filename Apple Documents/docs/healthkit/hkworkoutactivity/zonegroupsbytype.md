---
title: "zoneGroupsByType"
path: /documentation/healthkit/hkworkoutactivity/zonegroupsbytype
url: https://developer.apple.com/documentation/healthkit/hkworkoutactivity/zonegroupsbytype
kind: property
module: HealthKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# zoneGroupsByType

*Instance Property*

A property that contains a dictionary that maps quantity types to their zone groups for this activity.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
var zoneGroupsByType: [HKQuantityType : HKWorkoutZoneGroup]? { get }
```

## Mentioned in

- [Accessing workout zone data](../accessing-workout-zone-data.md)

## Discussion

This property provides zone data specific to the activity’s time range within the workout.

## See Also

### Accessing zone data

- [`zoneGroup(for:)`](zonegroup(for_)~fc486f.md) — Returns a zone group for the specified quantity type.
