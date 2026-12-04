---
title: "ProcessInfo.ActivityOptions"
path: /documentation/foundation/processinfo/activityoptions
url: https://developer.apple.com/documentation/foundation/processinfo/activityoptions
kind: struct
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# ProcessInfo.ActivityOptions

*Structure*

Option flags used with [`beginActivity(options:reason:)`](beginactivity(options_reason_)~a09b38.md) and [`performActivity(options:reason:using:)`](performactivity(options_reason_using_)~a3a990.md).

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct ActivityOptions
```

## Overview

To include one of these individual flags in one of the sets, use bitwise `OR`; for example, during a presentation you might use:

```objc
NSActivityUserInitiated | NSActivityIdleDisplaySleepDisabled
```

To exclude from one of the sets, use bitwise `AND` with `NOT`; for example, during a user initiated action that may be safely terminated with no application interaction in case of logout you might use:

```objc
NSActivityUserInitiated & ~NSActivitySuddenTerminationDisabled
```

## Topics

### Constants

- [`idleDisplaySleepDisabled`](activityoptions/idledisplaysleepdisabled.md) — A flag to require the screen to stay powered on.
- [`idleSystemSleepDisabled`](activityoptions/idlesystemsleepdisabled.md) — A flag to prevent idle sleep.
- [`suddenTerminationDisabled`](activityoptions/suddenterminationdisabled.md) — A flag to prevent sudden termination.
- [`automaticTerminationDisabled`](activityoptions/automaticterminationdisabled.md) — A flag to prevent automatic termination.
- [`userInitiated`](activityoptions/userinitiated.md) — A flag to indicate the app is performing a user-requested action.
- [`userInteractive`](activityoptions/userinteractive.md) — A flag to indicate the app is responding to user interaction.
- [`userInitiatedAllowingIdleSystemSleep`](activityoptions/userinitiatedallowingidlesystemsleep.md) — A flag to indicate the app is performing a user-requested action, but that the system can sleep on idle.
- [`background`](activityoptions/background.md) — A flag to indicate the app has initiated some kind of work, but not as the direct result of user request.
- [`latencyCritical`](activityoptions/latencycritical.md) — A flag to indicate the activity requires the highest amount of timer and I/O precision available.
- [`animationTrackingEnabled`](activityoptions/animationtrackingenabled.md) — A flag to track the activity with an animation signpost interval.
- [`trackingEnabled`](activityoptions/trackingenabled.md) — A flag to track the activity with a signpost interval.

### Initializers

- [`init(rawValue:)`](activityoptions/init(rawvalue_)~856649.md)
- [`idleDisplaySleepDisabled`](activityoptions/idledisplaysleepdisabled.md) — A flag to require the screen to stay powered on.
- [`idleSystemSleepDisabled`](activityoptions/idlesystemsleepdisabled.md) — A flag to prevent idle sleep.
- [`suddenTerminationDisabled`](activityoptions/suddenterminationdisabled.md) — A flag to prevent sudden termination.
- [`automaticTerminationDisabled`](activityoptions/automaticterminationdisabled.md) — A flag to prevent automatic termination.
- [`userInitiated`](activityoptions/userinitiated.md) — A flag to indicate the app is performing a user-requested action.
- [`userInteractive`](activityoptions/userinteractive.md) — A flag to indicate the app is responding to user interaction.
- [`userInitiatedAllowingIdleSystemSleep`](activityoptions/userinitiatedallowingidlesystemsleep.md) — A flag to indicate the app is performing a user-requested action, but that the system can sleep on idle.
- [`background`](activityoptions/background.md) — A flag to indicate the app has initiated some kind of work, but not as the direct result of user request.
- [`latencyCritical`](activityoptions/latencycritical.md) — A flag to indicate the activity requires the highest amount of timer and I/O precision available.
- [`animationTrackingEnabled`](activityoptions/animationtrackingenabled.md) — A flag to track the activity with an animation signpost interval.
- [`trackingEnabled`](activityoptions/trackingenabled.md) — A flag to track the activity with a signpost interval.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Managing activities

- [`beginActivity(options:reason:)`](beginactivity(options_reason_)~a09b38.md) — Begin an activity using the given options and reason.
- [`endActivity(_:)`](endactivity(__)~d061b7.md) — Ends the given activity.
- [`performActivity(options:reason:using:)`](performactivity(options_reason_using_)~a3a990.md) — Synchronously perform an activity defined by a given block using the given options.
- [`performExpiringActivity(withReason:using:)`](performexpiringactivity(withreason_using_)~e9c8fc.md) — Performs the specified block asynchronously and notifies you if the process is about to be suspended.
