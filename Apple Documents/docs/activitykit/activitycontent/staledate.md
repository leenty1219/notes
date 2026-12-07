---
title: "staleDate"
path: /documentation/activitykit/activitycontent/staledate
url: https://developer.apple.com/documentation/activitykit/activitycontent/staledate
kind: property
module: ActivityKit
platforms: "iOS 16.2+, iPadOS 16.2+"
---

# staleDate

*Instance Property*

The date when the system considers the Live Activity to be out of date.

**Availability:** iOS 16.2+, iPadOS 16.2+

```swift
let staleDate: Date?
```

## Mentioned in

- [Displaying live data with Live Activities](../displaying-live-data-with-live-activities.md)

## Discussion

When time reaches the configured stale date, the system considers the Live Activity out of date, and the [`ActivityState`](../activitystate.md) of the Live Activity changes to [`ActivityState.stale`](../activitystate/stale.md).

## See Also

### Describing a Live Activity

- [`init(state:staleDate:relevanceScore:)`](init(state_staledate_relevancescore_)~b7dc17.md) — Creates the object that describes the state and configuration of a Live Activity.
- [`state`](state.md) — The current state of a Live Activity in its life cycle.
- [`relevanceScore`](relevancescore.md) — A score you assign that determines the order in which your Live Activities appear when you start several Live Activities for your app.
