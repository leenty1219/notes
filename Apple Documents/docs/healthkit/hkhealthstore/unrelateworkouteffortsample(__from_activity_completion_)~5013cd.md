---
title: "unrelateWorkoutEffortSample(_:from:activity:completion:)"
path: /documentation/healthkit/hkhealthstore/unrelateworkouteffortsample(_:from:activity:completion:)
url: https://developer.apple.com/documentation/healthkit/hkhealthstore/unrelateworkouteffortsample(_:from:activity:completion:)
kind: method
module: HealthKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+, watchOS 11.0+"
---

# unrelateWorkoutEffortSample(_:from:activity:completion:)

*Instance Method*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+, watchOS 11.0+

```swift
func unrelateWorkoutEffortSample(_ sample: HKSample, from workout: HKWorkout, activity: HKWorkoutActivity?, completion: @escaping @Sendable (Bool, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

```swift
func unrelateWorkoutEffortSample(_ sample: HKSample, from workout: HKWorkout, activity: HKWorkoutActivity?) async throws -> Bool
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*
