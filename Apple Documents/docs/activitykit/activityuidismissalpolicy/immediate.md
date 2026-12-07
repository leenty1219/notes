---
title: "immediate"
path: /documentation/activitykit/activityuidismissalpolicy/immediate
url: https://developer.apple.com/documentation/activitykit/activityuidismissalpolicy/immediate
kind: property
module: ActivityKit
platforms: "iOS 16.1+, iPadOS 16.1+"
---

# immediate

*Type Property*

The system immediately removes the Live Activity that ended.

**Availability:** iOS 16.1+, iPadOS 16.1+

```swift
static let immediate: ActivityUIDismissalPolicy
```

## Mentioned in

- [Displaying live data with Live Activities](../displaying-live-data-with-live-activities.md)

## Discussion

With the `immediate` dismissal policy, the system immediately removes the ended Live Activity and the [`ActivityState`](../activitystate.md) changes to [`ActivityState.dismissed`](../activitystate/dismissed.md).

## See Also

### Dismissing a Live Activity

- [`default`](default.md) — The system’s default dismissal policy for the Live Activity.
- [`after(_:)`](after(__)~08da1f.md) — The system removes the Live Activity that ended at the specified time within a four-hour window.
