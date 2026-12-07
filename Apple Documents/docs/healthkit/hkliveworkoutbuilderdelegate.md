---
title: "HKLiveWorkoutBuilderDelegate"
path: /documentation/healthkit/hkliveworkoutbuilderdelegate
url: https://developer.apple.com/documentation/healthkit/hkliveworkoutbuilderdelegate
kind: protocol
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS, watchOS 5.0+"
---

# HKLiveWorkoutBuilderDelegate

*Protocol*

A protocol that defines methods for receiving updates from a live workout builder.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS, watchOS 5.0+

```swift
protocol HKLiveWorkoutBuilderDelegate : NSObjectProtocol
```

## Mentioned in

- [Running workout sessions](running-workout-sessions.md)
- [Accessing workout zone data](accessing-workout-zone-data.md)

## Overview

Conform to this protocol to receive notifications about workout data collection, events, activities, and zone changes during a live workout session.

## Topics

### Receiving data updates

- [`workoutBuilder(_:didCollectDataOf:)`](hkliveworkoutbuilderdelegate/workoutbuilder(__didcollectdataof_)~37c428.md) — Tells the delegate that new data has been added to the builder.
- [`workoutBuilderDidCollectEvent(_:)`](hkliveworkoutbuilderdelegate/workoutbuilderdidcollectevent(__)~df9baa.md) — Tells the delegate that a new event has been added to the builder.

### Receiving activity updates

- [`workoutBuilder(_:didBegin:)`](hkliveworkoutbuilderdelegate/workoutbuilder(__didbegin_)~4687fa.md) — Tells the delegate that a new workout activity has started.
- [`workoutBuilder(_:didEnd:)`](hkliveworkoutbuilderdelegate/workoutbuilder(__didend_)~5b2051.md) — Tells the delegate that the current workout activity has ended.

### Receiving zone updates

- [`workoutBuilder(_:didUpdateWorkoutZone:)`](hkliveworkoutbuilderdelegate/workoutbuilder(__didupdateworkoutzone_)~f8d5f0.md) — Tells the delegate that the person changed zones during the workout.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Sessions

- [Running workout sessions](running-workout-sessions.md) — Track a workout on Apple Watch.
- [Build a workout app for Apple Watch](build-a-workout-app-for-apple-watch.md) — Create your own workout app, quickly and easily, with HealthKit and SwiftUI.
- [Building a multidevice workout app](building-a-multidevice-workout-app.md) — Mirror a workout from a watchOS app to its companion iOS app, and perform bidirectional communication between them.
- [Building a workout app for iPhone and iPad](building-a-workout-app-for-iphone-and-ipad.md) — Start a workout in iOS, control it from the Lock Screen with App Intents, and present the workout status with Live Activities.
- [`HKWorkoutSession`](hkworkoutsession.md) — A session that tracks a person’s workout.
- [`HKWorkoutConfiguration`](hkworkoutconfiguration.md) — An object that contains configuration information about a workout session.
- [`HKWorkoutSessionState`](hkworkoutsessionstate.md) — A workout session’s state.
- [`HKLiveWorkoutBuilder`](hkliveworkoutbuilder.md) — A builder object that constructs a workout incrementally based on live data from an active workout session.
- [`HKLiveWorkoutDataSource`](hkliveworkoutdatasource.md) — A data source that automatically provides live data from an active workout session.
