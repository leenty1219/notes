---
title: "sampleBuffer"
path: /documentation/avfoundation/avcapturesynchronizedsamplebufferdata/samplebuffer
url: https://developer.apple.com/documentation/avfoundation/avcapturesynchronizedsamplebufferdata/samplebuffer
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# sampleBuffer

*Instance Property*

The depth data captured at this synchronization point.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var sampleBuffer: CMSampleBuffer { get }
```

## Discussion

Note that if the [`sampleBufferWasDropped`](samplebufferwasdropped.md) property is [`true`](../../swift/true.md), this [`CMSampleBuffer`](../../coremedia/cmsamplebuffer.md) object does not contain pixel data (instead, it contains only metadata).

This value is equivalent to that provided by the [`captureOutput(_:didOutput:from:)`](../avcapturevideodataoutputsamplebufferdelegate/captureoutput(__didoutput_from_)~0082f3.md) or [`captureOutput(_:didDrop:from:)`](../avcapturevideodataoutputsamplebufferdelegate/captureoutput(__diddrop_from_)~3fdfeb.md) delegate method when using a video data output without a data output synchronizer.
