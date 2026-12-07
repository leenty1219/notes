---
title: "orientation"
path: /documentation/avfoundation/avcapturevideopreviewlayer/orientation
url: https://developer.apple.com/documentation/avfoundation/avcapturevideopreviewlayer/orientation
kind: property
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 6.0), iPadOS 4.0+ (deprecated 6.0), Mac Catalyst 14.0+ (deprecated 13.1)"
---

# orientation

*Instance Property*

The layer’s orientation.

**Availability:** iOS 4.0+ (deprecated 6.0), iPadOS 4.0+ (deprecated 6.0), Mac Catalyst 14.0+ (deprecated 13.1)

```occ
@property (nonatomic) AVCaptureVideoOrientation orientation;
```

## Discussion

Changes in orientation are not supported on all hardware configurations. You should check the value of [`isVideoOrientationSupported`](../avcaptureconnection/isvideoorientationsupported.md) (`AVCaptureConnection`) before attempting to change the orientation of the receiver. An exception is raised if this requirement is ignored.

## See Also

### Layer configuration

- [`orientationSupported`](orientationsupported.md) — Indicates whether the layer display supports changing the orientation. *(deprecated)*
- [`mirrored`](mirrored.md) — Indicates whether the layer display is mirrored. *(deprecated)*
- [`mirroringSupported`](mirroringsupported.md) — Indicates whether the layer display supports mirroring. *(deprecated)*
- [`automaticallyAdjustsMirroring`](automaticallyadjustsmirroring.md) — Indicates whether the layer display automatically adjusts mirroring. *(deprecated)*
