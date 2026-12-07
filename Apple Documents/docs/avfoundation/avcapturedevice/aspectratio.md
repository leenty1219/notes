---
title: "AVCaptureDevice.AspectRatio"
path: /documentation/avfoundation/avcapturedevice/aspectratio
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/aspectratio
kind: struct
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# AVCaptureDevice.AspectRatio

*Structure*

String constants describing the different video aspect ratios you can configure for a particular device.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
struct AspectRatio
```

## Topics

### Aspect ratios

- [`ratio16x9`](aspectratio/ratio16x9.md) — An aspect ratio of 16x9.
- [`ratio1x1`](aspectratio/ratio1x1.md) — An aspect ratio of 1x1.
- [`ratio3x4`](aspectratio/ratio3x4.md) — An aspect ratio of 3x4.
- [`ratio4x3`](aspectratio/ratio4x3.md) — An aspect ratio of 4x3.
- [`ratio9x16`](aspectratio/ratio9x16.md) — An aspect ratio of 9x16.

### Initializers

- [`init(rawValue:)`](aspectratio/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring dynamic aspect ratio

- [`setDynamicAspectRatio(_:completionHandler:)`](setdynamicaspectratio(__completionhandler_)~bfef3d.md) — Updates the dynamic aspect ratio of the device.
- [`dynamicAspectRatio`](dynamicaspectratio.md) — A key-value observable property indicating the current aspect ratio for a device.
- [`dynamicDimensions`](dynamicdimensions.md) — A key-value observable property describing the output dimensions of the video buffer based on the device’s dynamic aspect ratio.
