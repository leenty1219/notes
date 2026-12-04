---
title: "update(using:)"
path: /documentation/activitykit/activity/update(using:)
url: https://developer.apple.com/documentation/activitykit/activity/update(using:)
kind: method
module: ActivityKit
platforms: "iOS 16.1+ (deprecated 16.2), iPadOS 16.1+ (deprecated 16.2)"
---

# update(using:)

*Instance Method*

Updates the dynamic content of the Live Activity.

**Availability:** iOS 16.1+ (deprecated 16.2), iPadOS 16.1+ (deprecated 16.2)

```swift
func update(using contentState: Activity<Attributes>.ContentState) async
```

## Parameters

- `contentState`: The updated dynamic content for the Live Activity. The size of the encoded content can’t exceed 4KB in size.

## Discussion

Use this function to update the Live Activity while your app is in the foreground or while it’s in the background — for example, by using [`Background Tasks`](../../backgroundtasks.md).

> **Note**
>
> The system ignores attempts to update a Live Activity that ended.

## See Also

### Deprecated

- [`request(attributes:contentState:pushType:)`](request(attributes_contentstate_pushtype_)~016ee8.md) — Requests and starts a Live Activity. *(deprecated)*
- [`update(using:alertConfiguration:)`](update(using_alertconfiguration_)~e3fd78.md) — Updates the dynamic content of a Live Activity and alerts a person about the Live Activity update. *(deprecated)*
- [`end(using:dismissalPolicy:)`](end(using_dismissalpolicy_)~4b4600.md) — Ends an active Live Activity. *(deprecated)*
- [`contentState`](contentstate-swift.property.md) — The dynamic content of a Live Activity. *(deprecated)*
- [`contentStateUpdates`](contentstateupdates-swift.property.md) — An asynchronous sequence you use to observe changes to the dynamic content of a Live Activity. *(deprecated)*
- [`Activity.ContentStateUpdates`](contentstateupdates-swift.struct.md) — A structure that offers functionality to observe changes to the dynamic content of a Live Activity. *(deprecated)*
