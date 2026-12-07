---
title: "widgetLargestAvailableDisplayMode"
path: /documentation/foundation/nsextensioncontext/widgetlargestavailabledisplaymode
url: https://developer.apple.com/documentation/foundation/nsextensioncontext/widgetlargestavailabledisplaymode
kind: property
module: Foundation
platforms: "iOS 10.0+ (deprecated 14.0), iPadOS 10.0+ (deprecated 14.0)"
---

# widgetLargestAvailableDisplayMode

*Instance Property*

The largest display mode the widget supports.

**Availability:** iOS 10.0+ (deprecated 14.0), iPadOS 10.0+ (deprecated 14.0)

```swift
var widgetLargestAvailableDisplayMode: NCWidgetDisplayMode { get set }
```

## Discussion

The default value of this property is [`NCWidgetDisplayMode.compact`](../../notificationcenter/ncwidgetdisplaymode/compact.md). At any time, you can change the largest display mode your widget supports by changing the value of this property. For example, you can update the property value as more or less content is available to display in your widget.

## See Also

### Deprecated

- [`completeRequest(withBroadcast:broadcastConfiguration:setupInfo:)`](completerequest(withbroadcast_broadcastconfiguration_setupinfo_)~98e16c.md) — Tells the host app to complete the app extension request with the specified broadcast information. *(deprecated)*
- [`widgetActiveDisplayMode`](widgetactivedisplaymode.md) — The active display mode of the widget. *(deprecated)*
- [`widgetMaximumSize(for:)`](widgetmaximumsize(for_)~b57736.md) — Returns the maximum size for the specified widget display mode. *(deprecated)*
