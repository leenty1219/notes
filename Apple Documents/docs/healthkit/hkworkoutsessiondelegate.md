---
title: "HKWorkoutSessionDelegate"
path: /documentation/healthkit/hkworkoutsessiondelegate
url: https://developer.apple.com/documentation/healthkit/hkworkoutsessiondelegate
kind: protocol
module: HealthKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 2.0+"
---

# HKWorkoutSessionDelegate

*Protocol*

The session delegate protocol that defines an interface for receiving notifications about errors and changes in the workout session’s state.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 2.0+

```swift
protocol HKWorkoutSessionDelegate : NSObjectProtocol
```

## Mentioned in

- [Running workout sessions](running-workout-sessions.md)

## Overview

All the methods are required. HealthKit calls these methods on an anonymous serial background queue.

## Topics

### Tracking workout sessions

- [`workoutSession(_:didChangeTo:from:date:)`](hkworkoutsessiondelegate/workoutsession(__didchangeto_from_date_)~b3725f.md) — Tells the delegate that the session’s state changed.
- [`workoutSession(_:didFailWithError:)`](hkworkoutsessiondelegate/workoutsession(__didfailwitherror_)~be7da0.md) — Tells the delegate that the session failed with an error.
- [`workoutSession(_:didGenerate:)`](hkworkoutsessiondelegate/workoutsession(__didgenerate_)~a5575a.md) — Tells the delegate that the system generated a workout event.
- [`workoutSession(_:didBeginActivityWith:date:)`](hkworkoutsessiondelegate/workoutsession(__didbeginactivitywith_date_)~483181.md) — Tells the delegate that a new workout session began.
- [`workoutSession(_:didEndActivityWith:date:)`](hkworkoutsessiondelegate/workoutsession(__didendactivitywith_date_)~2b3ba1.md) — Tells the session that the current workout activity ended.

### Working with mirrored sessions

- [`workoutSession(_:didDisconnectFromRemoteDeviceWithError:)`](hkworkoutsessiondelegate/workoutsession(__diddisconnectfromremotedevicewitherror_)~f94279.md) — Tells the delegate that the mirrored workout session disconnected from the primary session.
- [`workoutSession(_:didReceiveDataFromRemoteWorkoutSession:)`](hkworkoutsessiondelegate/workoutsession(__didreceivedatafromremoteworkoutsession_)~44bfc5.md) — Passes data from the remote workout session to the session delegate.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Monitoring the session

- [`delegate`](hkworkoutsession/delegate.md) — The workout session’s delegate.
