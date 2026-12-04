---
title: "pushTokenUpdates"
path: /documentation/activitykit/activity/pushtokenupdates-swift.property
url: https://developer.apple.com/documentation/activitykit/activity/pushtokenupdates-swift.property
kind: property
module: ActivityKit
platforms: "iOS 16.1+, iPadOS 16.1+"
---

# pushTokenUpdates

*Instance Property*

An asynchronous sequence you use to observe changes to the push token of a Live Activity.

**Availability:** iOS 16.1+, iPadOS 16.1+

```swift
var pushTokenUpdates: Activity<Attributes>.PushTokenUpdates { get }
```

## Mentioned in

- [Displaying live data with Live Activities](../displaying-live-data-with-live-activities.md)
- [Starting and updating Live Activities with ActivityKit push notifications](../starting-and-updating-live-activities-with-activitykit-push-notifications.md)

## See Also

### Using ActivityKit push notifications

- [`pushToken`](pushtoken.md) — The token you use to send ActivityKit push notifications to a Live Activity.
- [`Activity.PushTokenUpdates`](pushtokenupdates-swift.struct.md) — A structure that offers functionality to observe changes to the push token of a Live Activity.
- [`pushToStartToken`](pushtostarttoken.md) — The token you use to start a Live Activity with an ActivityKit push notification.
- [`pushToStartTokenUpdates`](pushtostarttokenupdates.md) — An asynchronous sequence you use to observe changes to the token for starting a Live Activity with an ActivityKit push notification.
