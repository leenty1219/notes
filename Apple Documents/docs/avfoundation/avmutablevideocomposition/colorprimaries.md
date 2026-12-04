---
title: "colorPrimaries"
path: /documentation/avfoundation/avmutablevideocomposition/colorprimaries
url: https://developer.apple.com/documentation/avfoundation/avmutablevideocomposition/colorprimaries
kind: property
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+"
---

# colorPrimaries

*Instance Property*

The color primaries used for video composition.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+

```swift
var colorPrimaries: String? { get set }
```

## Mentioned in

- [Tagging media with video color information](../tagging-media-with-video-color-information.md)

## Discussion

The default value is `nil`. When the value of this property is `nil`, the source’s color primaries are propagated and used. Valid values are those suitable for [`AVVideoColorPrimariesKey`](../avvideocolorprimarieskey.md).

## See Also

### Configuring color

- [`colorTransferFunction`](colortransferfunction.md) — The transfer function used for video composition.
- [`colorYCbCrMatrix`](colorycbcrmatrix.md) — The YCbCr matrix used for video composition.
