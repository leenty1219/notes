---
title: "update(using:alertConfiguration:)"
path: /documentation/activitykit/activity/update(using:alertconfiguration:)
url: https://developer.apple.com/documentation/activitykit/activity/update(using:alertconfiguration:)
kind: method
module: ActivityKit
platforms: "iOS 16.1+ (deprecated 16.2), iPadOS 16.1+ (deprecated 16.2)"
---

# update(using:alertConfiguration:)

*Instance Method*

Updates the dynamic content of a Live Activity and alerts a person about the Live Activity update.

**Availability:** iOS 16.1+ (deprecated 16.2), iPadOS 16.1+ (deprecated 16.2)

```swift
func update(using contentState: Activity<Attributes>.ContentState, alertConfiguration: AlertConfiguration? = nil) async
```

## Parameters

- `contentState`: The updated dynamic content for the Live Activity. The size of the encoded content can’t exceed 4KB in size.
- `alertConfiguration`: The alert configuration you use to configure how the system notifies a person about the updated content of the Live Activity.

## Discussion

The system ignores updates to a Live Activity that’s in the [`ActivityState.ended`](../activitystate/ended.md) state.

## See Also

### Deprecated

- [`request(attributes:contentState:pushType:)`](request(attributes_contentstate_pushtype_)~016ee8.md) — Requests and starts a Live Activity. *(deprecated)*
- [`update(using:)`](update(using_)~6b7932.md) — Updates the dynamic content of the Live Activity. *(deprecated)*
- [`end(using:dismissalPolicy:)`](end(using_dismissalpolicy_)~4b4600.md) — Ends an active Live Activity. *(deprecated)*
- [`contentState`](contentstate-swift.property.md) — The dynamic content of a Live Activity. *(deprecated)*
- [`contentStateUpdates`](contentstateupdates-swift.property.md) — An asynchronous sequence you use to observe changes to the dynamic content of a Live Activity. *(deprecated)*
- [`Activity.ContentStateUpdates`](contentstateupdates-swift.struct.md) — A structure that offers functionality to observe changes to the dynamic content of a Live Activity. *(deprecated)*
