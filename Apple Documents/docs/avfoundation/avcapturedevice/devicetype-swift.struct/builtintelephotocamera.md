---
title: "builtInTelephotoCamera"
path: /documentation/avfoundation/avcapturedevice/devicetype-swift.struct/builtintelephotocamera
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/devicetype-swift.struct/builtintelephotocamera
kind: property
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# builtInTelephotoCamera

*Type Property*

A built-in camera device type with a longer focal length than a wide-angle camera.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
static let builtInTelephotoCamera: AVCaptureDevice.DeviceType
```

## Discussion

You can only discover this device type using an [`AVCaptureDevice.DiscoverySession`](../discoverysession.md).

## See Also

### Cameras

- [`builtInWideAngleCamera`](builtinwideanglecamera.md) — A built-in wide-angle camera device type.
- [`builtInUltraWideCamera`](builtinultrawidecamera.md) — A built-in camera device type with a shorter focal length than a wide-angle camera.
- [`builtInDualCamera`](builtindualcamera.md) — A built-in camera device type that consists of a wide-angle and telephoto camera.
- [`builtInDualWideCamera`](builtindualwidecamera.md) — A built-in camera device type that consists of two cameras of fixed focal length, one ultrawide angle and one wide angle.
- [`builtInTripleCamera`](builtintriplecamera.md) — A built-in camera device type that consists of three cameras of fixed focal length, one ultrawide angle, one wide angle, and one telephoto.
- [`continuityCamera`](continuitycamera.md) — A Continuity Camera device type.
- [`builtInDuoCamera`](builtinduocamera.md) — A built-in dual camera device type. *(deprecated)*
