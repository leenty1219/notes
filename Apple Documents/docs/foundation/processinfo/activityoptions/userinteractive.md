---
title: "userInteractive"
path: /documentation/foundation/processinfo/activityoptions/userinteractive
url: https://developer.apple.com/documentation/foundation/processinfo/activityoptions/userinteractive
kind: property
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# userInteractive

*Type Property*

A flag to indicate the app is responding to user interaction.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static var userInteractive: ProcessInfo.ActivityOptions { get }
```

## Discussion

Examples of user-interactive actions include scrolling and interactively dismissing from a navigation controller.

## See Also

### Constants

- [`idleDisplaySleepDisabled`](idledisplaysleepdisabled.md) — A flag to require the screen to stay powered on.
- [`idleSystemSleepDisabled`](idlesystemsleepdisabled.md) — A flag to prevent idle sleep.
- [`suddenTerminationDisabled`](suddenterminationdisabled.md) — A flag to prevent sudden termination.
- [`automaticTerminationDisabled`](automaticterminationdisabled.md) — A flag to prevent automatic termination.
- [`userInitiated`](userinitiated.md) — A flag to indicate the app is performing a user-requested action.
- [`userInitiatedAllowingIdleSystemSleep`](userinitiatedallowingidlesystemsleep.md) — A flag to indicate the app is performing a user-requested action, but that the system can sleep on idle.
- [`background`](background.md) — A flag to indicate the app has initiated some kind of work, but not as the direct result of user request.
- [`latencyCritical`](latencycritical.md) — A flag to indicate the activity requires the highest amount of timer and I/O precision available.
- [`animationTrackingEnabled`](animationtrackingenabled.md) — A flag to track the activity with an animation signpost interval.
- [`trackingEnabled`](trackingenabled.md) — A flag to track the activity with a signpost interval.
