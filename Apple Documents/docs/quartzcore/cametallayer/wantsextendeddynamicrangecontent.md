---
title: "wantsExtendedDynamicRangeContent"
path: /documentation/quartzcore/cametallayer/wantsextendeddynamicrangecontent
url: https://developer.apple.com/documentation/quartzcore/cametallayer/wantsextendeddynamicrangecontent
kind: property
module: Core Animation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.11+, visionOS 1.0+"
---

# wantsExtendedDynamicRangeContent

*Instance Property*

Enables extended dynamic range values onscreen.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.11+, visionOS 1.0+

```swift
var wantsExtendedDynamicRangeContent: Bool { get set }
```

## Discussion

The default value is [`false`](../../swift/false.md). If any onscreen layer has this property set to [`true`](../../swift/true.md), all rendered content is clamped to the screen’s [`maximumExtendedDynamicRangeColorComponentValue`](../../appkit/nsscreen/maximumextendeddynamicrangecolorcomponentvalue.md) value rather than `1.0`.

## See Also

### Related Documentation

- [`maximumExtendedDynamicRangeColorComponentValue`](../../appkit/nsscreen/maximumextendeddynamicrangecolorcomponentvalue.md) — The current maximum color component value for the screen.

### Configuring Extended Dynamic Range Behavior

- [`edrMetadata`](edrmetadata.md) — Metadata describing the tone mapping to apply to the extended dynamic range (EDR) values in the layer.
