---
title: "completeRequest(withBroadcast:broadcastConfiguration:setupInfo:)"
path: /documentation/foundation/nsextensioncontext/completerequest(withbroadcast:broadcastconfiguration:setupinfo:)
url: https://developer.apple.com/documentation/foundation/nsextensioncontext/completerequest(withbroadcast:broadcastconfiguration:setupinfo:)
kind: method
module: Foundation
platforms: "iOS 10.0+ (deprecated 11.0), iPadOS 10.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), tvOS 10.0+ (deprecated 11.0), visionOS 1.0+ (deprecated 1.0)"
---

# completeRequest(withBroadcast:broadcastConfiguration:setupInfo:)

*Instance Method*

Tells the host app to complete the app extension request with the specified broadcast information.

**Availability:** iOS 10.0+ (deprecated 11.0), iPadOS 10.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), tvOS 10.0+ (deprecated 11.0), visionOS 1.0+ (deprecated 1.0)

```swift
func completeRequest(withBroadcast broadcastURL: URL, broadcastConfiguration: RPBroadcastConfiguration, setupInfo: [String : any NSCoding & NSObjectProtocol]?)
```

## See Also

### Deprecated

- [`widgetActiveDisplayMode`](widgetactivedisplaymode.md) — The active display mode of the widget. *(deprecated)*
- [`widgetLargestAvailableDisplayMode`](widgetlargestavailabledisplaymode.md) — The largest display mode the widget supports. *(deprecated)*
- [`widgetMaximumSize(for:)`](widgetmaximumsize(for_)~b57736.md) — Returns the maximum size for the specified widget display mode. *(deprecated)*
