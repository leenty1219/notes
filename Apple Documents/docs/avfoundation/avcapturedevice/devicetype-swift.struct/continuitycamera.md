---
title: "continuityCamera"
path: /documentation/avfoundation/avcapturedevice/devicetype-swift.struct/continuitycamera
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/devicetype-swift.struct/continuitycamera
kind: property
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# continuityCamera

*Type Property*

A Continuity Camera device type.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
static let continuityCamera: AVCaptureDevice.DeviceType
```

## Discussion

You discover devices of this type using an [`AVCaptureDevice.DiscoverySession`](../discoverysession.md) of by calling the device’s [`default(_:for:position:)`](../default(__for_position_)~a37cce.md) method.

## See Also

### Cameras

- [`builtInWideAngleCamera`](builtinwideanglecamera.md) — A built-in wide-angle camera device type.
- [`builtInUltraWideCamera`](builtinultrawidecamera.md) — A built-in camera device type with a shorter focal length than a wide-angle camera.
- [`builtInTelephotoCamera`](builtintelephotocamera.md) — A built-in camera device type with a longer focal length than a wide-angle camera.
- [`builtInDualCamera`](builtindualcamera.md) — A built-in camera device type that consists of a wide-angle and telephoto camera.
- [`builtInDualWideCamera`](builtindualwidecamera.md) — A built-in camera device type that consists of two cameras of fixed focal length, one ultrawide angle and one wide angle.
- [`builtInTripleCamera`](builtintriplecamera.md) — A built-in camera device type that consists of three cameras of fixed focal length, one ultrawide angle, one wide angle, and one telephoto.
- [`builtInDuoCamera`](builtinduocamera.md) — A built-in dual camera device type. *(deprecated)*
