---
title: "supportedDepthDataFormats"
path: /documentation/avfoundation/avcapturedevice/format/supporteddepthdataformats
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/supporteddepthdataformats
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# supportedDepthDataFormats

*Instance Property*

The list of data formats compatible with this video format.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var supportedDepthDataFormats: [AVCaptureDevice.Format] { get }
```

## Discussion

Depth data capture requires a compatible pairing of video format and depth data format. After you set a capture device’s [`activeFormat`](../activeformat.md) property to this format, you can set the device’s [`activeDepthDataFormat`](../activedepthdataformat.md) property to one of the formats in this array.

Supported depth data formats always match the aspect ratio of their corresponding video format.

## See Also

### Determining depth capture support

- [`supportedVideoZoomFactorsForDepthDataDelivery`](supportedvideozoomfactorsfordepthdatadelivery.md) — The zoom factors that a format supports for depth data delivery. *(deprecated)*
