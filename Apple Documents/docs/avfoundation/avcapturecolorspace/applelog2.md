---
title: "AVCaptureColorSpace.appleLog2"
path: /documentation/avfoundation/avcapturecolorspace/applelog2
url: https://developer.apple.com/documentation/avfoundation/avcapturecolorspace/applelog2
kind: case
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, tvOS 26.0+"
---

# AVCaptureColorSpace.appleLog2

*Case*

The Apple Log 2 Color space, which uses Apple Gamut as the color primaries, and an Apple defined Log curve as a transfer function. When you set this as the active color space on an [`AVCaptureDevice`](../avcapturedevice.md), any [`AVCapturePhotoOutput`](../avcapturephotooutput.md) or [`AVCaptureStillImageOutput`](../avcapturestillimageoutput.md) connected to the same [`AVCaptureDevice`](../avcapturedevice.md) is made inactive (its [`isActive`](../avcaptureconnection/isactive.md) property returns `false`).

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, tvOS 26.0+

```swift
case appleLog2
```

## See Also

### Color spaces

- [`AVCaptureColorSpace.sRGB`](srgb.md) — The standard RGB color space.
- [`AVCaptureColorSpace.P3_D65`](p3_d65.md) — The P3 D65 wide color space that uses Illuminant D65 as the white point.
- [`AVCaptureColorSpace.HLG_BT2020`](hlg_bt2020.md) — The BT.2020 wide color space that uses Illuminant D65 as the white point and Hybrid Log-Gamma (HLG) as the transfer function.
- [`AVCaptureColorSpace.appleLog`](applelog.md) — The Apple Log Color space, which uses BT2020 as the color primaries, and an Apple-defined Log curve as a transfer function.
