---
title: "HKWorkoutSession"
path: /documentation/healthkit/hkworkoutsession
url: https://developer.apple.com/documentation/healthkit/hkworkoutsession
kind: class
module: HealthKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 2.0+"
---

# HKWorkoutSession

*Class*

A session that tracks a person’s workout.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 2.0+

```swift
class HKWorkoutSession
```

## Mentioned in

- [Running workout sessions](running-workout-sessions.md)

## Overview

The session fine-tunes Apple Watch’s sensors for the specified activity. All workout sessions generate high-frequency heart rate samples; however, an outdoor cycling activity generates accurate location data, while an indoor cycling activity doesn’t.

Collecting heart rate data on iPhone or iPad requires pairing with an external heart rate sensor because these devices don’t have one. iPhone and iPad can collect various workout metrics, but the system may generate different samples than those specifically requested by an app.

You can modify the default types of data collected during a workout. After someone saves a workout, you can access and display summary statistics or chart metrics over time.

iPhone typically locks during workouts. For privacy reasons, health data usually isn’t accessible while the device is locked. However, the system can prompt someone to provide your app access to workout data even when their device is locked. You can then display Live Activities on the Lock Screen, providing health metrics without requiring the person to unlock their phone.

Siri support extends to the Lock Screen, allowing people to start, pause, resume, or cancel workouts hands-free. You can integrate Siri intents into your apps to enable this functionality.

Apple Watch runs one workout session at a time. If a second workout starts while your workout is running, your [`HKWorkoutSessionDelegate`](hkworkoutsessiondelegate.md) object receives an [`HKError.Code.errorAnotherWorkoutSessionStarted`](hkerror/code/erroranotherworkoutsessionstarted.md) error, and your session ends.

## Topics

### Creating workout sessions

- [`init(healthStore:configuration:)`](hkworkoutsession/init(healthstore_configuration_)~b47d40.md) — Returns a newly instantiated workout session with an associated workout builder.

### Monitoring the session

- [`delegate`](hkworkoutsession/delegate.md) — The workout session’s delegate.
- [`HKWorkoutSessionDelegate`](hkworkoutsessiondelegate.md) — The session delegate protocol that defines an interface for receiving notifications about errors and changes in the workout session’s state.

### Accessing the workout builder

- [`associatedWorkoutBuilder()`](hkworkoutsession/associatedworkoutbuilder().md) — Returns the live workout builder associated with the workout session.

### Managing the workout

- [`prepare()`](hkworkoutsession/prepare().md) — Prepares the workout session.
- [`startActivity(with:)`](hkworkoutsession/startactivity(with_)~da7add.md) — Starts the workout session activity, and sets the start date.
- [`pause()`](hkworkoutsession/pause().md) — Pauses the workout session.
- [`resume()`](hkworkoutsession/resume().md) — Resumes the workout session.
- [`stopActivity(with:)`](hkworkoutsession/stopactivity(with_)~63fa5f.md) — Stops the workout session activity, and sets the end date.
- [`end()`](hkworkoutsession/end().md) — Ends the workout session.

### Working with remote workout sessions

- [`startMirroringToCompanionDevice(completion:)`](hkworkoutsession/startmirroringtocompaniondevice(completion_)~812017.md) — Starts mirroring the workout session to the companion iOS device.
- [`stopMirroringToCompanionDevice(completion:)`](hkworkoutsession/stopmirroringtocompaniondevice(completion_)~8a936c.md) — Stops mirroring the workout session to the companion iOS device.
- [`sendToRemoteWorkoutSession(data:completion:)`](hkworkoutsession/sendtoremoteworkoutsession(data_completion_)~42100f.md) — Sends the provided data to the remote workout session.

### Accessing session data

- [`endDate`](hkworkoutsession/enddate.md) — The ending time and date for this workout session.
- [`startDate`](hkworkoutsession/startdate.md) — The starting time and date for this workout session.
- [`state`](hkworkoutsession/state.md) — The workout session’s current state.
- [`type`](hkworkoutsession/type.md) — A value that indicates whether the session is a primary session or a mirrored session.
- [`workoutConfiguration`](hkworkoutsession/workoutconfiguration.md) — The configuration object that describes this workout.

### Managing workout activities

- [`currentActivity`](hkworkoutsession/currentactivity.md) — The current workout activity.
- [`beginNewActivity(configuration:date:metadata:)`](hkworkoutsession/beginnewactivity(configuration_date_metadata_)~2c7b1d.md) — Begins a new workout activity in the workout session.
- [`endCurrentActivity(on:)`](hkworkoutsession/endcurrentactivity(on_)~01ff30.md) — Ends the current workout activity.

### Deprecated methods

- [`init(activityType:locationType:)`](hkworkoutsession/init(activitytype_locationtype_)~3b2c3c.md) — Returns a newly instantiated workout session. *(deprecated)*
- [`init(configuration:)`](hkworkoutsession/init(configuration_)~7890ba.md) — Returns a newly instantiated workout session. *(deprecated)*
- [`activityType`](hkworkoutsession/activitytype.md) — The workout activity performed during this session. *(deprecated)*
- [`locationType`](hkworkoutsession/locationtype.md) — A value that indicates whether the workout session occurred indoors or outdoors. *(deprecated)*

### Initializers

- [`init(coder:)`](hkworkoutsession/init(coder_)~4dd5ba.md)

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
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Sessions

- [Running workout sessions](running-workout-sessions.md) — Track a workout on Apple Watch.
- [Build a workout app for Apple Watch](build-a-workout-app-for-apple-watch.md) — Create your own workout app, quickly and easily, with HealthKit and SwiftUI.
- [Building a multidevice workout app](building-a-multidevice-workout-app.md) — Mirror a workout from a watchOS app to its companion iOS app, and perform bidirectional communication between them.
- [Building a workout app for iPhone and iPad](building-a-workout-app-for-iphone-and-ipad.md) — Start a workout in iOS, control it from the Lock Screen with App Intents, and present the workout status with Live Activities.
- [`HKWorkoutConfiguration`](hkworkoutconfiguration.md) — An object that contains configuration information about a workout session.
- [`HKWorkoutSessionState`](hkworkoutsessionstate.md) — A workout session’s state.
- [`HKLiveWorkoutBuilder`](hkliveworkoutbuilder.md) — A builder object that constructs a workout incrementally based on live data from an active workout session.
- [`HKLiveWorkoutBuilderDelegate`](hkliveworkoutbuilderdelegate.md) — A protocol that defines methods for receiving updates from a live workout builder.
- [`HKLiveWorkoutDataSource`](hkliveworkoutdatasource.md) — A data source that automatically provides live data from an active workout session.
