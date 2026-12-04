---
title: "widgetMaximumSize(for:)"
path: /documentation/foundation/nsextensioncontext/widgetmaximumsize(for:)
url: https://developer.apple.com/documentation/foundation/nsextensioncontext/widgetmaximumsize(for:)
kind: method
module: Foundation
platforms: "iOS 10.0+ (deprecated 14.0), iPadOS 10.0+ (deprecated 14.0)"
---

# widgetMaximumSize(for:)

*Instance Method*

Returns the maximum size for the specified widget display mode.

**Availability:** iOS 10.0+ (deprecated 14.0), iPadOS 10.0+ (deprecated 14.0)

```swift
func widgetMaximumSize(for displayMode: NCWidgetDisplayMode) -> CGSize
```

## Parameters

- `displayMode`: The active display mode of the widget. For possible values, see [`NCWidgetDisplayMode`](../../notificationcenter/ncwidgetdisplaymode.md).

## See Also

### Deprecated

- [`completeRequest(withBroadcast:broadcastConfiguration:setupInfo:)`](completerequest(withbroadcast_broadcastconfiguration_setupinfo_)~98e16c.md) — Tells the host app to complete the app extension request with the specified broadcast information. *(deprecated)*
- [`widgetActiveDisplayMode`](widgetactivedisplaymode.md) — The active display mode of the widget. *(deprecated)*
- [`widgetLargestAvailableDisplayMode`](widgetlargestavailabledisplaymode.md) — The largest display mode the widget supports. *(deprecated)*
