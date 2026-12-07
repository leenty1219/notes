---
title: "containsTweening"
path: /documentation/avfoundation/avvideocompositioninstructionprotocol/containstweening
url: https://developer.apple.com/documentation/avfoundation/avvideocompositioninstructionprotocol/containstweening
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# containsTweening

*Instance Property*

A Boolean value that indicates whether the composition contains tweening.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var containsTweening: Bool { get }
```

## Discussion

A value of [`true`](../../swift/true.md) indicates that rendering a frame from the same source buffers and the same composition instruction at two different [`compositionTime`](../avasynchronousvideocompositionrequest/compositiontime.md) values may yield different output frames. A value of [`false`](../../swift/false.md) indicates that two compositions yield the same frame.
