---
title: "colorTransferFunction"
path: /documentation/avfoundation/avmutablevideocomposition/colortransferfunction
url: https://developer.apple.com/documentation/avfoundation/avmutablevideocomposition/colortransferfunction
kind: property
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+"
---

# colorTransferFunction

*Instance Property*

The transfer function used for video composition.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+

```swift
var colorTransferFunction: String? { get set }
```

## Mentioned in

- [Tagging media with video color information](../tagging-media-with-video-color-information.md)

## Discussion

The default value is `nil`. When the value of this property is `nil`, the source’s transfer function is propagated and used. Valid values are those suitable for [`AVVideoTransferFunctionKey`](../avvideotransferfunctionkey.md).

## See Also

### Configuring color

- [`colorPrimaries`](colorprimaries.md) — The color primaries used for video composition.
- [`colorYCbCrMatrix`](colorycbcrmatrix.md) — The YCbCr matrix used for video composition.
