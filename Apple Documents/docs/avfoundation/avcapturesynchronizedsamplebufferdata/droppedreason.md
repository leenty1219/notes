---
title: "droppedReason"
path: /documentation/avfoundation/avcapturesynchronizedsamplebufferdata/droppedreason
url: https://developer.apple.com/documentation/avfoundation/avcapturesynchronizedsamplebufferdata/droppedreason
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# droppedReason

*Instance Property*

A value indicating why the capture output failed to deliver sample buffers, if applicable.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var droppedReason: AVCaptureOutput.DataDroppedReason { get }
```

## See Also

### Handling dropped data

- [`sampleBufferWasDropped`](samplebufferwasdropped.md) — A Boolean value indicating whether sample buffers were discarded between capture and processing.
