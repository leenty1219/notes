---
title: "init(healthStore:workoutConfiguration:)"
path: /documentation/healthkit/hkliveworkoutdatasource/init(healthstore:workoutconfiguration:)
url: https://developer.apple.com/documentation/healthkit/hkliveworkoutdatasource/init(healthstore:workoutconfiguration:)
kind: init
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS, watchOS 5.0+"
---

# init(healthStore:workoutConfiguration:)

*Initializer*

Creates a new data source based on the provided workout configuration.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS, watchOS 5.0+

```swift
init(healthStore: HKHealthStore, workoutConfiguration configuration: HKWorkoutConfiguration?)
```

## See Also

### Creating a live data source

- [`typesToCollect`](typestocollect.md) — The quantity type samples that the data source automatically sends to the workout builder.
