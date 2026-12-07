---
title: "enablePostProcessing"
path: /documentation/avfoundation/avvideocompositioninstructionprotocol/enablepostprocessing
url: https://developer.apple.com/documentation/avfoundation/avvideocompositioninstructionprotocol/enablepostprocessing
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# enablePostProcessing

*Instance Property*

A Boolean value that indicates whether the composition enables post-processing.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var enablePostProcessing: Bool { get }
```

## Discussion

A value of [`false`](../../swift/false.md) indicates to skip post-processing for the duration of the instruction.
