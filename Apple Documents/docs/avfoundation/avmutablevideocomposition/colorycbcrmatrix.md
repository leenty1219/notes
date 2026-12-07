---
title: "colorYCbCrMatrix"
path: /documentation/avfoundation/avmutablevideocomposition/colorycbcrmatrix
url: https://developer.apple.com/documentation/avfoundation/avmutablevideocomposition/colorycbcrmatrix
kind: property
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+"
---

# colorYCbCrMatrix

*Instance Property*

The YCbCr matrix used for video composition.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+

```swift
var colorYCbCrMatrix: String? { get set }
```

## Mentioned in

- [Tagging media with video color information](../tagging-media-with-video-color-information.md)

## Discussion

The default value is `nil`. When the value of this property is `nil`, the source’s matrix is propagated and used. Valid values are those suitable for [`AVVideoYCbCrMatrixKey`](../avvideoycbcrmatrixkey.md).

## See Also

### Configuring color

- [`colorPrimaries`](colorprimaries.md) — The color primaries used for video composition.
- [`colorTransferFunction`](colortransferfunction.md) — The transfer function used for video composition.
