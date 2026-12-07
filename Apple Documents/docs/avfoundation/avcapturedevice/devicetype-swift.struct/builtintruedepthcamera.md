---
title: "builtInTrueDepthCamera"
path: /documentation/avfoundation/avcapturedevice/devicetype-swift.struct/builtintruedepthcamera
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/devicetype-swift.struct/builtintruedepthcamera
kind: property
module: AVFoundation
platforms: "iOS 11.1+, iPadOS 11.1+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# builtInTrueDepthCamera

*Type Property*

A device that consists of two cameras, one Infrared and one YUV.

**Availability:** iOS 11.1+, iPadOS 11.1+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
static let builtInTrueDepthCamera: AVCaptureDevice.DeviceType
```

## Mentioned in

- [Capturing photos with depth](../../capturing-photos-with-depth.md)

## Discussion

The infrared camera provides high-quality depth information that’s synchronized and perspective corrected to the frame the YUV camera produces. While the resolution of the depth data and YUV frames may differ, their field of view and aspect ratio always match.

> **Important**
>
>  To obtain a device of this type, use the [`default(_:for:position:)`](../default(__for_position_)~a37cce.md) method or the [`AVCaptureDevice.DiscoverySession`](../discoverysession.md) class. Other methods don’t discover devices of this type.

## See Also

### Depth sensing

- [`builtInLiDARDepthCamera`](builtinlidardepthcamera.md) — A device that consists of two cameras, one LiDAR and one YUV.
