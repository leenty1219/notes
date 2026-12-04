---
title: "activityStateUpdates"
path: /documentation/activitykit/activity/activitystateupdates-swift.property
url: https://developer.apple.com/documentation/activitykit/activity/activitystateupdates-swift.property
kind: property
module: ActivityKit
platforms: "iOS 16.1+, iPadOS 16.1+"
---

# activityStateUpdates

*Instance Property*

An asynchronous sequence you use to observe activity state changes.

**Availability:** iOS 16.1+, iPadOS 16.1+

```swift
var activityStateUpdates: Activity<Attributes>.ActivityStateUpdates { get }
```

## Mentioned in

- [Displaying live data with Live Activities](../displaying-live-data-with-live-activities.md)
- [Starting and updating Live Activities with ActivityKit push notifications](../starting-and-updating-live-activities-with-activitykit-push-notifications.md)

## See Also

### Observing the Live Activity life cycle

- [`activityState`](activitystate.md) — The current state of a Live Activity in its life cycle.
- [`ActivityState`](../activitystate.md) — The enum that describes the state of a Live Activity in its life cycle.
- [`Activity.ActivityStateUpdates`](activitystateupdates-swift.struct.md) — A structure that offers functionality to observe state changes of a Live Activity.
