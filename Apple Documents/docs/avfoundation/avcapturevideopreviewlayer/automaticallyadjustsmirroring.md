---
title: "automaticallyAdjustsMirroring"
path: /documentation/avfoundation/avcapturevideopreviewlayer/automaticallyadjustsmirroring
url: https://developer.apple.com/documentation/avfoundation/avcapturevideopreviewlayer/automaticallyadjustsmirroring
kind: property
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 6.0), iPadOS 4.0+ (deprecated 6.0), Mac Catalyst 14.0+ (deprecated 13.1)"
---

# automaticallyAdjustsMirroring

*Instance Property*

Indicates whether the layer display automatically adjusts mirroring.

**Availability:** iOS 4.0+ (deprecated 6.0), iPadOS 4.0+ (deprecated 6.0), Mac Catalyst 14.0+ (deprecated 13.1)

```occ
@property (nonatomic) BOOL automaticallyAdjustsMirroring;
```

## Discussion

For some session configurations, preview will be mirrored by default.

When the value of this property is [`true`](../../swift/true.md), the value of [`mirrored`](mirrored.md) may change depending on the configuration of the session, for example after switching to a different capture device input.

## See Also

### Layer configuration

- [`orientation`](orientation.md) — The layer’s orientation. *(deprecated)*
- [`orientationSupported`](orientationsupported.md) — Indicates whether the layer display supports changing the orientation. *(deprecated)*
- [`mirrored`](mirrored.md) — Indicates whether the layer display is mirrored. *(deprecated)*
- [`mirroringSupported`](mirroringsupported.md) — Indicates whether the layer display supports mirroring. *(deprecated)*
