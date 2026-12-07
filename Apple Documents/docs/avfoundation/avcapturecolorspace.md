---
title: "AVCaptureColorSpace"
path: /documentation/avfoundation/avcapturecolorspace
url: https://developer.apple.com/documentation/avfoundation/avcapturecolorspace
kind: enum
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+"
---

# AVCaptureColorSpace

*Enumeration*

An enumeration of color spaces a device can support.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+

```swift
enum AVCaptureColorSpace
```

## Overview

By default, a capture session automatically enables wide-gamut capture for supported devices and capture workflows.

## Topics

### Color spaces

- [`AVCaptureColorSpace.sRGB`](avcapturecolorspace/srgb.md) — The standard RGB color space.
- [`AVCaptureColorSpace.P3_D65`](avcapturecolorspace/p3_d65.md) — The P3 D65 wide color space that uses Illuminant D65 as the white point.
- [`AVCaptureColorSpace.HLG_BT2020`](avcapturecolorspace/hlg_bt2020.md) — The BT.2020 wide color space that uses Illuminant D65 as the white point and Hybrid Log-Gamma (HLG) as the transfer function.
- [`AVCaptureColorSpace.appleLog`](avcapturecolorspace/applelog.md) — The Apple Log Color space, which uses BT2020 as the color primaries, and an Apple-defined Log curve as a transfer function.
- [`AVCaptureColorSpace.appleLog2`](avcapturecolorspace/applelog2.md) — The Apple Log 2 Color space, which uses Apple Gamut as the color primaries, and an Apple defined Log curve as a transfer function. When you set this as the active color space on an [`AVCaptureDevice`](avcapturedevice.md), any [`AVCapture...

### Initializers

- [`init(rawValue:)`](avcapturecolorspace/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring color space settings

- [`activeColorSpace`](avcapturedevice/activecolorspace.md) — The currently active color space for capture.
