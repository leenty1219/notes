---
title: "pushToStartTokenUpdates"
path: /documentation/activitykit/activity/pushtostarttokenupdates
url: https://developer.apple.com/documentation/activitykit/activity/pushtostarttokenupdates
kind: property
module: ActivityKit
platforms: "iOS 17.2+, iPadOS 17.2+"
---

# pushToStartTokenUpdates

*Type Property*

An asynchronous sequence you use to observe changes to the token for starting a Live Activity with an ActivityKit push notification.

**Availability:** iOS 17.2+, iPadOS 17.2+

```swift
static var pushToStartTokenUpdates: Activity<Attributes>.PushTokenUpdates { get }
```

## Mentioned in

- [Starting and updating Live Activities with ActivityKit push notifications](../starting-and-updating-live-activities-with-activitykit-push-notifications.md)

## Discussion

Adopt push notifications to not only update ongoing Live Activities, but also to start a new Live Activity. For additional information, see [Starting and updating Live Activities with ActivityKit push notifications](../starting-and-updating-live-activities-with-activitykit-push-notifications.md).

## See Also

### Using ActivityKit push notifications

- [`pushToken`](pushtoken.md) — The token you use to send ActivityKit push notifications to a Live Activity.
- [`pushTokenUpdates`](pushtokenupdates-swift.property.md) — An asynchronous sequence you use to observe changes to the push token of a Live Activity.
- [`Activity.PushTokenUpdates`](pushtokenupdates-swift.struct.md) — A structure that offers functionality to observe changes to the push token of a Live Activity.
- [`pushToStartToken`](pushtostarttoken.md) — The token you use to start a Live Activity with an ActivityKit push notification.
