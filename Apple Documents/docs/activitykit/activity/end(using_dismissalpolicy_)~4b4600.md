---
title: "end(using:dismissalPolicy:)"
path: /documentation/activitykit/activity/end(using:dismissalpolicy:)
url: https://developer.apple.com/documentation/activitykit/activity/end(using:dismissalpolicy:)
kind: method
module: ActivityKit
platforms: "iOS 16.1+ (deprecated 16.2), iPadOS 16.1+ (deprecated 16.2)"
---

# end(using:dismissalPolicy:)

*Instance Method*

Ends an active Live Activity.

**Availability:** iOS 16.1+ (deprecated 16.2), iPadOS 16.1+ (deprecated 16.2)

```swift
func end(using contentState: Activity<Attributes>.ContentState? = nil, dismissalPolicy: ActivityUIDismissalPolicy = .default) async
```

## Parameters

- `contentState`: The latest and final dynamic content for the Live Activity that ended. The size of the encoded content can’t exceed 4KB in size.
- `dismissalPolicy`: Describes how and when the system should dismiss a Live Activity and and remove it from the Lock Screen.

## Discussion

End an active Live Activity while your app is in the foreground or while it’s in the background — for example, by using [`Background Tasks`](../../backgroundtasks.md).

Include updated data in the `contentState` parameter to ensure the Live Activity shows the latest and final content update after it ends. This is important because the Live Activity remains visible until the system or the person removes it.

## See Also

### Deprecated

- [`request(attributes:contentState:pushType:)`](request(attributes_contentstate_pushtype_)~016ee8.md) — Requests and starts a Live Activity. *(deprecated)*
- [`update(using:)`](update(using_)~6b7932.md) — Updates the dynamic content of the Live Activity. *(deprecated)*
- [`update(using:alertConfiguration:)`](update(using_alertconfiguration_)~e3fd78.md) — Updates the dynamic content of a Live Activity and alerts a person about the Live Activity update. *(deprecated)*
- [`contentState`](contentstate-swift.property.md) — The dynamic content of a Live Activity. *(deprecated)*
- [`contentStateUpdates`](contentstateupdates-swift.property.md) — An asynchronous sequence you use to observe changes to the dynamic content of a Live Activity. *(deprecated)*
- [`Activity.ContentStateUpdates`](contentstateupdates-swift.struct.md) — A structure that offers functionality to observe changes to the dynamic content of a Live Activity. *(deprecated)*
