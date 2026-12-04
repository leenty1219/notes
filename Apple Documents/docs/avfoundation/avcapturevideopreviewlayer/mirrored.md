---
title: "mirrored"
path: /documentation/avfoundation/avcapturevideopreviewlayer/mirrored
url: https://developer.apple.com/documentation/avfoundation/avcapturevideopreviewlayer/mirrored
kind: property
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 6.0), iPadOS 4.0+ (deprecated 6.0), Mac Catalyst 14.0+ (deprecated 13.1)"
---

# mirrored

*Instance Property*

Indicates whether the layer display is mirrored.

**Availability:** iOS 4.0+ (deprecated 6.0), iPadOS 4.0+ (deprecated 6.0), Mac Catalyst 14.0+ (deprecated 13.1)

```occ
@property (nonatomic, getter=isMirrored) BOOL mirrored;
```

## Discussion

To change the value of this property, the value of [`automaticallyAdjustsMirroring`](automaticallyadjustsmirroring.md) must be [`false`](../../swift/false.md).

Mirroring is not supported on all hardware configurations. You should check the value of [`isVideoMirroringSupported`](../avcaptureconnection/isvideomirroringsupported.md) (`AVCaptureConnection`) before attempting to change this value.

## See Also

### Layer configuration

- [`orientation`](orientation.md) — The layer’s orientation. *(deprecated)*
- [`orientationSupported`](orientationsupported.md) — Indicates whether the layer display supports changing the orientation. *(deprecated)*
- [`mirroringSupported`](mirroringsupported.md) — Indicates whether the layer display supports mirroring. *(deprecated)*
- [`automaticallyAdjustsMirroring`](automaticallyadjustsmirroring.md) — Indicates whether the layer display automatically adjusts mirroring. *(deprecated)*
