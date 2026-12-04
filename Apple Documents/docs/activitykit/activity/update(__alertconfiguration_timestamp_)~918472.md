---
title: "update(_:alertConfiguration:timestamp:)"
path: /documentation/activitykit/activity/update(_:alertconfiguration:timestamp:)
url: https://developer.apple.com/documentation/activitykit/activity/update(_:alertconfiguration:timestamp:)
kind: method
module: ActivityKit
platforms: "iOS 17.2+, iPadOS 17.2+"
---

# update(_:alertConfiguration:timestamp:)

*Instance Method*

Updates the dynamic content of a Live Activity and alerts a person about the Live Activity update.

**Availability:** iOS 17.2+, iPadOS 17.2+

```swift
func update(_ content: ActivityContent<Activity<Attributes>.ContentState>, alertConfiguration: AlertConfiguration? = nil, timestamp: Date) async
```

## Parameters

- `content`: The updated dynamic content for the Live Activity. The size of its [`state`](../activitycontent/state.md) property can’t exceed 4KB in size.
- `alertConfiguration`: The alert configuration you use to configure how the system notifies a person about the updated content of the Live Activity.
- `timestamp`: The time the data in the payload was generated. If this is older than a previous update or push payload, the system ignores this update.

## Discussion

The system ignores updates to a Live Activity that’s in the [`ActivityState.ended`](../activitystate/ended.md) state.

## See Also

### Updating a Live Activity

- [`update(_:)`](update(__)~30a533.md) — Updates the dynamic content of the Live Activity.
- [`update(_:alertConfiguration:)`](update(__alertconfiguration_)~fe1e45.md) — Updates the dynamic content of a Live Activity and alerts a person about the Live Activity update.
- [`AlertConfiguration`](../alertconfiguration.md) — A structure you use to configure an alert that appears when you update your Live Activity.
