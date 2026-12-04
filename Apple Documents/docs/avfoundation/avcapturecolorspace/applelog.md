---
title: "AVCaptureColorSpace.appleLog"
path: /documentation/avfoundation/avcapturecolorspace/applelog
url: https://developer.apple.com/documentation/avfoundation/avcapturecolorspace/applelog
kind: case
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, tvOS 17.0+"
---

# AVCaptureColorSpace.appleLog

*Case*

The Apple Log Color space, which uses BT2020 as the color primaries, and an Apple-defined Log curve as a transfer function.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, tvOS 17.0+

```swift
case appleLog
```

## See Also

### Color spaces

- [`AVCaptureColorSpace.sRGB`](srgb.md) — The standard RGB color space.
- [`AVCaptureColorSpace.P3_D65`](p3_d65.md) — The P3 D65 wide color space that uses Illuminant D65 as the white point.
- [`AVCaptureColorSpace.HLG_BT2020`](hlg_bt2020.md) — The BT.2020 wide color space that uses Illuminant D65 as the white point and Hybrid Log-Gamma (HLG) as the transfer function.
- [`AVCaptureColorSpace.appleLog2`](applelog2.md) — The Apple Log 2 Color space, which uses Apple Gamut as the color primaries, and an Apple defined Log curve as a transfer function. When you set this as the active color space on an [`AVCaptureDevice`](../avcapturedevice.md), any [`AVCapt...
