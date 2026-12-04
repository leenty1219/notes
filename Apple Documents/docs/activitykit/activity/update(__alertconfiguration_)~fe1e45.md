---
title: "update(_:alertConfiguration:)"
path: /documentation/activitykit/activity/update(_:alertconfiguration:)
url: https://developer.apple.com/documentation/activitykit/activity/update(_:alertconfiguration:)
kind: method
module: ActivityKit
platforms: "iOS 16.2+, iPadOS 16.2+"
---

# update(_:alertConfiguration:)

*Instance Method*

Updates the dynamic content of a Live Activity and alerts a person about the Live Activity update.

**Availability:** iOS 16.2+, iPadOS 16.2+

```swift
func update(_ content: ActivityContent<Activity<Attributes>.ContentState>, alertConfiguration: AlertConfiguration? = nil) async
```

## Parameters

- `content`: The updated dynamic content for the Live Activity. The size of its [`state`](../activitycontent/state.md) property can’t exceed 4KB in size.
- `alertConfiguration`: The alert configuration you use to configure how the system notifies a person about the updated content of the Live Activity.

## Mentioned in

- [Displaying live data with Live Activities](../displaying-live-data-with-live-activities.md)

## Discussion

The system ignores updates to a Live Activity that’s in the [`ActivityState.ended`](../activitystate/ended.md) state.

## See Also

### Updating a Live Activity

- [`update(_:)`](update(__)~30a533.md) — Updates the dynamic content of the Live Activity.
- [`AlertConfiguration`](../alertconfiguration.md) — A structure you use to configure an alert that appears when you update your Live Activity.
- [`update(_:alertConfiguration:timestamp:)`](update(__alertconfiguration_timestamp_)~918472.md) — Updates the dynamic content of a Live Activity and alerts a person about the Live Activity update.
