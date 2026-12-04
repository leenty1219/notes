---
title: "activities"
path: /documentation/activitykit/activity/activities
url: https://developer.apple.com/documentation/activitykit/activity/activities
kind: property
module: ActivityKit
platforms: "iOS 16.1+, iPadOS 16.1+"
---

# activities

*Type Property*

An array of your app’s current Live Activities.

**Availability:** iOS 16.1+, iPadOS 16.1+

```swift
static var activities: [Activity<Attributes>] { get }
```

## Mentioned in

- [Displaying live data with Live Activities](../displaying-live-data-with-live-activities.md)

## See Also

### Accessing Live Activities

- [`activityUpdates`](activityupdates-swift.type.property.md) — An asynchronous sequence you use to observe changes to ongoing Live Activities and to asynchronously access a Live Activity when you start it.
- [`Activity.ActivityUpdates`](activityupdates-swift.struct.md) — A structure that offers functionality to observe changes to a Live Activity.
