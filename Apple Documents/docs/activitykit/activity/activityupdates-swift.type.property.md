---
title: "activityUpdates"
path: /documentation/activitykit/activity/activityupdates-swift.type.property
url: https://developer.apple.com/documentation/activitykit/activity/activityupdates-swift.type.property
kind: property
module: ActivityKit
platforms: "iOS 16.1+, iPadOS 16.1+"
---

# activityUpdates

*Type Property*

An asynchronous sequence you use to observe changes to ongoing Live Activities and to asynchronously access a Live Activity when you start it.

**Availability:** iOS 16.1+, iPadOS 16.1+

```swift
static var activityUpdates: Activity<Attributes>.ActivityUpdates { get }
```

## Mentioned in

- [Displaying live data with Live Activities](../displaying-live-data-with-live-activities.md)

## See Also

### Accessing Live Activities

- [`activities`](activities.md) — An array of your app’s current Live Activities.
- [`Activity.ActivityUpdates`](activityupdates-swift.struct.md) — A structure that offers functionality to observe changes to a Live Activity.
