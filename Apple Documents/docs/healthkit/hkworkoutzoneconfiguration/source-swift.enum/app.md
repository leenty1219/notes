---
title: "HKWorkoutZoneConfiguration.Source.app"
path: /documentation/healthkit/hkworkoutzoneconfiguration/source-swift.enum/app
url: https://developer.apple.com/documentation/healthkit/hkworkoutzoneconfiguration/source-swift.enum/app
kind: case
module: HealthKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# HKWorkoutZoneConfiguration.Source.app

*Case*

A case that indicates an app provided the zones for a specific workout.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
case app
```

## Discussion

Apps create custom zone configurations by calling [`init(quantityType:zoneBoundaries:)`](../init(quantitytype_zoneboundaries_)~067c58.md) and applying them to workouts with [`setCustomZoneConfiguration(_:for:)`](../../hkworkoutbuilder/setcustomzoneconfiguration(__for_)~da58c6.md). Custom configurations apply only to the workout in which they’re set, and don’t modify the person’s preferred zones.

## See Also

### Identifying the source

- [`HKWorkoutZoneConfiguration.Source.system`](system.md) — A case that indicates the system generated the zones automatically.
- [`HKWorkoutZoneConfiguration.Source.user`](user.md) — A case that indicates the person configured the zones manually in Health Settings.
