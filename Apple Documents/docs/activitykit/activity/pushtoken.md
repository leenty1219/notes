---
title: "pushToken"
path: /documentation/activitykit/activity/pushtoken
url: https://developer.apple.com/documentation/activitykit/activity/pushtoken
kind: property
module: ActivityKit
platforms: "iOS 16.1+, iPadOS 16.1+"
---

# pushToken

*Instance Property*

The token you use to send ActivityKit push notifications to a Live Activity.

**Availability:** iOS 16.1+, iPadOS 16.1+

```swift
var pushToken: Data? { get }
```

## Mentioned in

- [Starting and updating Live Activities with ActivityKit push notifications](../starting-and-updating-live-activities-with-activitykit-push-notifications.md)

## Discussion

The push token for a Live Activity may change over time. Use the [`pushTokenUpdates`](pushtokenupdates-swift.property.md) asynchronous sequence to receive the updated push token. When you receive an updated push token, make sure to send it to your server and invalidate the outdated token.

## See Also

### Using ActivityKit push notifications

- [`pushTokenUpdates`](pushtokenupdates-swift.property.md) — An asynchronous sequence you use to observe changes to the push token of a Live Activity.
- [`Activity.PushTokenUpdates`](pushtokenupdates-swift.struct.md) — A structure that offers functionality to observe changes to the push token of a Live Activity.
- [`pushToStartToken`](pushtostarttoken.md) — The token you use to start a Live Activity with an ActivityKit push notification.
- [`pushToStartTokenUpdates`](pushtostarttokenupdates.md) — An asynchronous sequence you use to observe changes to the token for starting a Live Activity with an ActivityKit push notification.
