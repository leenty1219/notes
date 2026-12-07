---
title: "pushToStartToken"
path: /documentation/activitykit/activity/pushtostarttoken
url: https://developer.apple.com/documentation/activitykit/activity/pushtostarttoken
kind: property
module: ActivityKit
platforms: "iOS 17.2+, iPadOS 17.2+"
---

# pushToStartToken

*Type Property*

The token you use to start a Live Activity with an ActivityKit push notification.

**Availability:** iOS 17.2+, iPadOS 17.2+

```swift
static var pushToStartToken: Data? { get }
```

## Discussion

The push token for a Live Activity may change over time. Use the [`pushToStartTokenUpdates`](pushtostarttokenupdates.md) asynchronous sequence to receive an updated push-to-start token. When you receive an updated push token, make sure to send it to your server and invalidate the outdated token.

## See Also

### Using ActivityKit push notifications

- [`pushToken`](pushtoken.md) — The token you use to send ActivityKit push notifications to a Live Activity.
- [`pushTokenUpdates`](pushtokenupdates-swift.property.md) — An asynchronous sequence you use to observe changes to the push token of a Live Activity.
- [`Activity.PushTokenUpdates`](pushtokenupdates-swift.struct.md) — A structure that offers functionality to observe changes to the push token of a Live Activity.
- [`pushToStartTokenUpdates`](pushtostarttokenupdates.md) — An asynchronous sequence you use to observe changes to the token for starting a Live Activity with an ActivityKit push notification.
