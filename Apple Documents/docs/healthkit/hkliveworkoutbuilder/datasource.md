---
title: "dataSource"
path: /documentation/healthkit/hkliveworkoutbuilder/datasource
url: https://developer.apple.com/documentation/healthkit/hkliveworkoutbuilder/datasource
kind: property
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS, watchOS 5.0+"
---

# dataSource

*Instance Property*

A data source that provides live data from a workout session automatically.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS, watchOS 5.0+

```swift
var dataSource: HKLiveWorkoutDataSource? { get set }
```

## See Also

### Configuring a live workout builder

- [`workoutSession`](workoutsession.md) — The workout session created by the data source and associated with this builder.
- [`delegate`](delegate.md) — The live builder’s delegate.
