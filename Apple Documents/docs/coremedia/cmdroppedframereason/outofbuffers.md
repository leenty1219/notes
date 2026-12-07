---
title: "CMDroppedFrameReason.outOfBuffers"
path: /documentation/coremedia/cmdroppedframereason/outofbuffers
url: https://developer.apple.com/documentation/coremedia/cmdroppedframereason/outofbuffers
kind: case
module: Core Media
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CMDroppedFrameReason.outOfBuffers

*Case*

The frame was dropped because the module providing frames is out of buffers.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
case outOfBuffers
```

## Discussion

When the module providing sample buffers has run out of source buffers. This condition is typically caused by the client holding onto buffers for too long and can be alleviated by returning buffers to the provider by releasing the buffers.
