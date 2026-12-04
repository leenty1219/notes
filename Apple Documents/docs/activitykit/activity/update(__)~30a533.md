---
title: "update(_:)"
path: /documentation/activitykit/activity/update(_:)
url: https://developer.apple.com/documentation/activitykit/activity/update(_:)
kind: method
module: ActivityKit
platforms: "iOS 16.2+, iPadOS 16.2+"
---

# update(_:)

*Instance Method*

Updates the dynamic content of the Live Activity.

**Availability:** iOS 16.2+, iPadOS 16.2+

```swift
func update(_ content: ActivityContent<Activity<Attributes>.ContentState>) async
```

## Parameters

- `content`: The updated dynamic content for the Live Activity. The size of its [`state`](../activitycontent/state.md) property can’t exceed 4KB in size.

## Mentioned in

- [Displaying live data with Live Activities](../displaying-live-data-with-live-activities.md)

## Discussion

Use this function to update the Live Activity while your app is in the foreground or while it’s in the background — for example, by using [`Background Tasks`](../../backgroundtasks.md).

> **Note**
>
> The system ignores attempts to update a Live Activity that ended.

## See Also

### Updating a Live Activity

- [`update(_:alertConfiguration:)`](update(__alertconfiguration_)~fe1e45.md) — Updates the dynamic content of a Live Activity and alerts a person about the Live Activity update.
- [`AlertConfiguration`](../alertconfiguration.md) — A structure you use to configure an alert that appears when you update your Live Activity.
- [`update(_:alertConfiguration:timestamp:)`](update(__alertconfiguration_timestamp_)~918472.md) — Updates the dynamic content of a Live Activity and alerts a person about the Live Activity update.
