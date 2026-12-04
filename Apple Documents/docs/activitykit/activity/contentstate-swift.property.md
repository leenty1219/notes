---
title: "contentState"
path: /documentation/activitykit/activity/contentstate-swift.property
url: https://developer.apple.com/documentation/activitykit/activity/contentstate-swift.property
kind: property
module: ActivityKit
platforms: "iOS 16.1+ (deprecated 16.2), iPadOS 16.1+ (deprecated 16.2)"
---

# contentState

*Instance Property*

The dynamic content of a Live Activity.

**Availability:** iOS 16.1+ (deprecated 16.2), iPadOS 16.1+ (deprecated 16.2)

```swift
var contentState: Activity<Attributes>.ContentState { get }
```

## See Also

### Deprecated

- [`request(attributes:contentState:pushType:)`](request(attributes_contentstate_pushtype_)~016ee8.md) — Requests and starts a Live Activity. *(deprecated)*
- [`update(using:)`](update(using_)~6b7932.md) — Updates the dynamic content of the Live Activity. *(deprecated)*
- [`update(using:alertConfiguration:)`](update(using_alertconfiguration_)~e3fd78.md) — Updates the dynamic content of a Live Activity and alerts a person about the Live Activity update. *(deprecated)*
- [`end(using:dismissalPolicy:)`](end(using_dismissalpolicy_)~4b4600.md) — Ends an active Live Activity. *(deprecated)*
- [`contentStateUpdates`](contentstateupdates-swift.property.md) — An asynchronous sequence you use to observe changes to the dynamic content of a Live Activity. *(deprecated)*
- [`Activity.ContentStateUpdates`](contentstateupdates-swift.struct.md) — A structure that offers functionality to observe changes to the dynamic content of a Live Activity. *(deprecated)*
