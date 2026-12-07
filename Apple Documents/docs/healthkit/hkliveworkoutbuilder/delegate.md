---
title: "delegate"
path: /documentation/healthkit/hkliveworkoutbuilder/delegate
url: https://developer.apple.com/documentation/healthkit/hkliveworkoutbuilder/delegate
kind: property
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS, watchOS 5.0+"
---

# delegate

*Instance Property*

The live builder’s delegate.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS, watchOS 5.0+

```swift
weak var delegate: (any HKLiveWorkoutBuilderDelegate)? { get set }
```

## See Also

### Configuring a live workout builder

- [`dataSource`](datasource.md) — A data source that provides live data from a workout session automatically.
- [`workoutSession`](workoutsession.md) — The workout session created by the data source and associated with this builder.
