---
title: "state"
path: /documentation/activitykit/activitycontent/state
url: https://developer.apple.com/documentation/activitykit/activitycontent/state
kind: property
module: ActivityKit
platforms: "iOS 16.2+, iPadOS 16.2+"
---

# state

*Instance Property*

The current state of a Live Activity in its life cycle.

**Availability:** iOS 16.2+, iPadOS 16.2+

```swift
let state: State
```

## Discussion

This value is the same as [`activityState`](../activity/activitystate.md).

## See Also

### Describing a Live Activity

- [`init(state:staleDate:relevanceScore:)`](init(state_staledate_relevancescore_)~b7dc17.md) — Creates the object that describes the state and configuration of a Live Activity.
- [`staleDate`](staledate.md) — The date when the system considers the Live Activity to be out of date.
- [`relevanceScore`](relevancescore.md) — A score you assign that determines the order in which your Live Activities appear when you start several Live Activities for your app.
