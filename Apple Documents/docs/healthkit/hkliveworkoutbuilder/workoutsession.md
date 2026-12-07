---
title: "workoutSession"
path: /documentation/healthkit/hkliveworkoutbuilder/workoutsession
url: https://developer.apple.com/documentation/healthkit/hkliveworkoutbuilder/workoutsession
kind: property
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS, watchOS 5.0+"
---

# workoutSession

*Instance Property*

The workout session created by the data source and associated with this builder.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS, watchOS 5.0+

```swift
weak var workoutSession: HKWorkoutSession? { get }
```

## See Also

### Configuring a live workout builder

- [`dataSource`](datasource.md) — A data source that provides live data from a workout session automatically.
- [`delegate`](delegate.md) — The live builder’s delegate.
