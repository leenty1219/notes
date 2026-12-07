---
title: "workoutBuilder(_:didCollectDataOf:)"
path: /documentation/healthkit/hkliveworkoutbuilderdelegate/workoutbuilder(_:didcollectdataof:)
url: https://developer.apple.com/documentation/healthkit/hkliveworkoutbuilderdelegate/workoutbuilder(_:didcollectdataof:)
kind: method
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 13.0+, watchOS 5.0+"
---

# workoutBuilder(_:didCollectDataOf:)

*Instance Method*

Tells the delegate that new data has been added to the builder.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 13.0+, watchOS 5.0+

```swift
func workoutBuilder(_ workoutBuilder: HKLiveWorkoutBuilder, didCollectDataOf collectedTypes: Set<HKSampleType>)
```

## Mentioned in

- [Running workout sessions](../running-workout-sessions.md)

## See Also

### Receiving data updates

- [`workoutBuilderDidCollectEvent(_:)`](workoutbuilderdidcollectevent(__)~df9baa.md) — Tells the delegate that a new event has been added to the builder.
