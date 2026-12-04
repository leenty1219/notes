---
title: "AVVideoColorPropertiesKey"
path: /documentation/avfoundation/avvideocolorpropertieskey
url: https://developer.apple.com/documentation/avfoundation/avvideocolorpropertieskey
kind: var
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 10.0+, visionOS 1.0+"
---

# AVVideoColorPropertiesKey

*Global Variable*

The key for a dictionary that contains properties specifying video color.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 10.0+, visionOS 1.0+

```swift
let AVVideoColorPropertiesKey: String
```

## Mentioned in

- [Setting color properties for a specific resolution](setting-color-properties-for-a-specific-resolution.md)
- [Tagging media with video color information](tagging-media-with-video-color-information.md)

## Discussion

The dictionary must contain the keys [`AVVideoColorPrimariesKey`](avvideocolorprimarieskey.md), [`AVVideoTransferFunctionKey`](avvideotransferfunctionkey.md), and [`AVVideoYCbCrMatrixKey`](avvideoycbcrmatrixkey.md).

## See Also

### Color properties

- [Setting color properties for a specific resolution](setting-color-properties-for-a-specific-resolution.md) — Choose the proper color property keys for the desired color range.
- [`AVVideoAllowWideColorKey`](avvideoallowwidecolorkey.md) — The key for a dictionary that indicates whether the client can process wide color.
- [`AVVideoColorPrimariesKey`](avvideocolorprimarieskey.md) — The key to identify color primaries in a color properties dictionary.
- [`AVVideoColorPrimaries_EBU_3213`](avvideocolorprimaries_ebu_3213.md) — The color primary is in the EBU Tech. 3213 color space.
- [`AVVideoColorPrimaries_ITU_R_2020`](avvideocolorprimaries_itu_r_2020.md) — The color primary is in the ITU_R BT.2020 color space for ultra high definition television.
- [`AVVideoColorPrimaries_ITU_R_709_2`](avvideocolorprimaries_itu_r_709_2.md) — The color primary is in the ITU_R BT.709 color space.
- [`AVVideoColorPrimaries_P3_D65`](avvideocolorprimaries_p3_d65.md) — The color primary uses the DCI-P3 D65 color space.
- [`AVVideoColorPrimaries_SMPTE_C`](avvideocolorprimaries_smpte_c.md) — The color primary uses the SMPTE C color space.
- [`AVVideoLogTransferFunctionKey`](avvideologtransferfunctionkey.md)
- [`AVVideoLogTransferFunction_AppleLog`](avvideologtransferfunction_applelog.md)
- [`AVVideoLogTransferFunction_AppleLog2`](avvideologtransferfunction_applelog2.md)
- [`AVVideoTransferFunctionKey`](avvideotransferfunctionkey.md) — The key to identify the transfer function in a color properties dictionary.
- [`AVVideoTransferFunction_IEC_sRGB`](avvideotransferfunction_iec_srgb.md) — The transfer function for the IEC sRGB color space.
- [`AVVideoTransferFunction_ITU_R_2100_HLG`](avvideotransferfunction_itu_r_2100_hlg.md) — The transfer function for the ITU_R BT.2100 color space.
- [`AVVideoTransferFunction_ITU_R_709_2`](avvideotransferfunction_itu_r_709_2.md) — The transfer function for the ITU_R BT.709 color space.
