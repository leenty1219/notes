---
title: "associatedWorkoutBuilder()"
path: /documentation/healthkit/hkworkoutsession/associatedworkoutbuilder()
url: https://developer.apple.com/documentation/healthkit/hkworkoutsession/associatedworkoutbuilder()
kind: method
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, watchOS 5.0+"
---

# associatedWorkoutBuilder()

*Instance Method*

Returns the live workout builder associated with the workout session.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, watchOS 5.0+

```swift
func associatedWorkoutBuilder() -> HKLiveWorkoutBuilder
```

## See Also

### Related Documentation

- [`HKLiveWorkoutBuilder`](../hkliveworkoutbuilder.md) — A builder object that constructs a workout incrementally based on live data from an active workout session.
- [`HKLiveWorkoutBuilderDelegate`](../hkliveworkoutbuilderdelegate.md) — A protocol that defines methods for receiving updates from a live workout builder.
