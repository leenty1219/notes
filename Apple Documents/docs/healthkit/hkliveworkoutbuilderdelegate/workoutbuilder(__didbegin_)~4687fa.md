---
title: "workoutBuilder(_:didBegin:)"
path: /documentation/healthkit/hkliveworkoutbuilderdelegate/workoutbuilder(_:didbegin:)
url: https://developer.apple.com/documentation/healthkit/hkliveworkoutbuilderdelegate/workoutbuilder(_:didbegin:)
kind: method
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 13.0+, watchOS 9.0+"
---

# workoutBuilder(_:didBegin:)

*Instance Method*

Tells the delegate that a new workout activity has started.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 13.0+, watchOS 9.0+

```swift
optional func workoutBuilder(_ workoutBuilder: HKLiveWorkoutBuilder, didBegin workoutActivity: HKWorkoutActivity)
```

## Parameters

- `workoutBuilder`: The workout builder that received the new activity.
- `workoutActivity`: A new workout activity, currently in progress.

## See Also

### Receiving activity updates

- [`workoutBuilder(_:didEnd:)`](workoutbuilder(__didend_)~5b2051.md) — Tells the delegate that the current workout activity has ended.
