---
title: "AVCaptureColorSpace.HLG_BT2020"
path: /documentation/avfoundation/avcapturecolorspace/hlg_bt2020
url: https://developer.apple.com/documentation/avfoundation/avcapturecolorspace/hlg_bt2020
kind: case
module: AVFoundation
platforms: "iOS 14.1+, iPadOS 14.1+, Mac Catalyst 14.1+, tvOS 17.0+"
---

# AVCaptureColorSpace.HLG_BT2020

*Case*

The BT.2020 wide color space that uses Illuminant D65 as the white point and Hybrid Log-Gamma (HLG) as the transfer function.

**Availability:** iOS 14.1+, iPadOS 14.1+, Mac Catalyst 14.1+, tvOS 17.0+

```swift
case HLG_BT2020
```

## See Also

### Color spaces

- [`AVCaptureColorSpace.sRGB`](srgb.md) — The standard RGB color space.
- [`AVCaptureColorSpace.P3_D65`](p3_d65.md) — The P3 D65 wide color space that uses Illuminant D65 as the white point.
- [`AVCaptureColorSpace.appleLog`](applelog.md) — The Apple Log Color space, which uses BT2020 as the color primaries, and an Apple-defined Log curve as a transfer function.
- [`AVCaptureColorSpace.appleLog2`](applelog2.md) — The Apple Log 2 Color space, which uses Apple Gamut as the color primaries, and an Apple defined Log curve as a transfer function. When you set this as the active color space on an [`AVCaptureDevice`](../avcapturedevice.md), any [`AVCapt...
