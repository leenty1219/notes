---
title: "sampleBufferRenderer"
path: /documentation/avfoundation/avsamplebufferdisplaylayer/samplebufferrenderer
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferdisplaylayer/samplebufferrenderer
kind: property
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# sampleBufferRenderer

*Instance Property*

An object that enqueues video sample buffers for rendering.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
var sampleBufferRenderer: AVSampleBufferVideoRenderer { get }
```

## Discussion

This object allows you to safely enqueue sample buffers from a background thread.
