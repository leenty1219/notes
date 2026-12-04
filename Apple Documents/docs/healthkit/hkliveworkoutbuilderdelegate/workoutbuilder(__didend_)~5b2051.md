---
title: "workoutBuilder(_:didEnd:)"
path: /documentation/healthkit/hkliveworkoutbuilderdelegate/workoutbuilder(_:didend:)
url: https://developer.apple.com/documentation/healthkit/hkliveworkoutbuilderdelegate/workoutbuilder(_:didend:)
kind: method
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 13.0+, watchOS 9.0+"
---

# workoutBuilder(_:didEnd:)

*Instance Method*

Tells the delegate that the current workout activity has ended.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 13.0+, watchOS 9.0+

```swift
optional func workoutBuilder(_ workoutBuilder: HKLiveWorkoutBuilder, didEnd workoutActivity: HKWorkoutActivity)
```

## Parameters

- `workoutBuilder`: The workout builder that received the new activity.
- `workoutActivity`: The workout activity that just ended.

## See Also

### Receiving activity updates

- [`workoutBuilder(_:didBegin:)`](workoutbuilder(__didbegin_)~4687fa.md) — Tells the delegate that a new workout activity has started.
