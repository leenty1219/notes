---
title: "workoutConfiguration"
path: /documentation/healthkit/hkworkoutbuilder/workoutconfiguration
url: https://developer.apple.com/documentation/healthkit/hkworkoutbuilder/workoutconfiguration
kind: property
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+"
---

# workoutConfiguration

*Instance Property*

The configuration information for the workout.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+

```swift
@NSCopying var workoutConfiguration: HKWorkoutConfiguration { get }
```

## See Also

### Creating the builder

- [`init(healthStore:configuration:device:)`](init(healthstore_configuration_device_)~645b55.md) — Returns a new workout builder object that is not connected to a workout session or other data source.
- [`device`](device.md) — The device associated with the workout.
