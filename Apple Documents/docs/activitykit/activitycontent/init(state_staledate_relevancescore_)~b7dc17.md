---
title: "init(state:staleDate:relevanceScore:)"
path: /documentation/activitykit/activitycontent/init(state:staledate:relevancescore:)
url: https://developer.apple.com/documentation/activitykit/activitycontent/init(state:staledate:relevancescore:)
kind: init
module: ActivityKit
platforms: "iOS 16.2+, iPadOS 16.2+"
---

# init(state:staleDate:relevanceScore:)

*Initializer*

Creates the object that describes the state and configuration of a Live Activity.

**Availability:** iOS 16.2+, iPadOS 16.2+

```swift
init(state: State, staleDate: Date?, relevanceScore: Double = 0.0)
```

## See Also

### Describing a Live Activity

- [`state`](state.md) — The current state of a Live Activity in its life cycle.
- [`staleDate`](staledate.md) — The date when the system considers the Live Activity to be out of date.
- [`relevanceScore`](relevancescore.md) — A score you assign that determines the order in which your Live Activities appear when you start several Live Activities for your app.
