---
title: "droppedReason"
path: /documentation/avfoundation/avcapturesynchronizeddepthdata/droppedreason
url: https://developer.apple.com/documentation/avfoundation/avcapturesynchronizeddepthdata/droppedreason
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# droppedReason

*Instance Property*

A value indicating why the capture output failed to deliver depth data, if applicable.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var droppedReason: AVCaptureOutput.DataDroppedReason { get }
```

## See Also

### Handling dropped data

- [`depthDataWasDropped`](depthdatawasdropped.md) — A Boolean value indicating whether depth data was discarded between capture and processing.
