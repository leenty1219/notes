---
title: "init(healthStore:configuration:device:)"
path: /documentation/healthkit/hkworkoutbuilder/init(healthstore:configuration:device:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutbuilder/init(healthstore:configuration:device:)
kind: init
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+"
---

# init(healthStore:configuration:device:)

*Initializer*

Returns a new workout builder object that is not connected to a workout session or other data source.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+

```swift
init(healthStore: HKHealthStore, configuration: HKWorkoutConfiguration, device: HKDevice?)
```

## See Also

### Creating the builder

- [`device`](device.md) — The device associated with the workout.
- [`workoutConfiguration`](workoutconfiguration.md) — The configuration information for the workout.
