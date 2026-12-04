---
title: "HKWorkoutConfiguration"
path: /documentation/healthkit/hkworkoutconfiguration
url: https://developer.apple.com/documentation/healthkit/hkworkoutconfiguration
kind: class
module: HealthKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+"
---

# HKWorkoutConfiguration

*Class*

An object that contains configuration information about a workout session.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+

```swift
class HKWorkoutConfiguration
```

## Overview

As with many HealthKit classes, don’t subclass the [`HKWorkoutConfiguration`](hkworkoutconfiguration.md) class.

## Topics

### Session settings

- [`activityType`](hkworkoutconfiguration/activitytype.md) — The workout session’s activity type.
- [`locationType`](hkworkoutconfiguration/locationtype.md) — The workout session’s location.
- [`HKWorkoutSessionLocationType`](hkworkoutsessionlocationtype.md) — A constant indicating whether the workout session takes place indoors or outdoors.
- [`swimmingLocationType`](hkworkoutconfiguration/swimminglocationtype.md) — The workout session’s swimming location.
- [`HKWorkoutSwimmingLocationType`](hkworkoutswimminglocationtype.md) — The possible locations for swimming.
- [`lapLength`](hkworkoutconfiguration/laplength.md) — The length of the lap for a workout session.

### Initializers

- [`init(coder:)`](hkworkoutconfiguration/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Sessions

- [Running workout sessions](running-workout-sessions.md) — Track a workout on Apple Watch.
- [Build a workout app for Apple Watch](build-a-workout-app-for-apple-watch.md) — Create your own workout app, quickly and easily, with HealthKit and SwiftUI.
- [Building a multidevice workout app](building-a-multidevice-workout-app.md) — Mirror a workout from a watchOS app to its companion iOS app, and perform bidirectional communication between them.
- [Building a workout app for iPhone and iPad](building-a-workout-app-for-iphone-and-ipad.md) — Start a workout in iOS, control it from the Lock Screen with App Intents, and present the workout status with Live Activities.
- [`HKWorkoutSession`](hkworkoutsession.md) — A session that tracks a person’s workout.
- [`HKWorkoutSessionState`](hkworkoutsessionstate.md) — A workout session’s state.
- [`HKLiveWorkoutBuilder`](hkliveworkoutbuilder.md) — A builder object that constructs a workout incrementally based on live data from an active workout session.
- [`HKLiveWorkoutBuilderDelegate`](hkliveworkoutbuilderdelegate.md) — A protocol that defines methods for receiving updates from a live workout builder.
- [`HKLiveWorkoutDataSource`](hkliveworkoutdatasource.md) — A data source that automatically provides live data from an active workout session.
