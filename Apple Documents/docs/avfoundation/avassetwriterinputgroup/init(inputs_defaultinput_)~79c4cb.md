---
title: "init(inputs:defaultInput:)"
path: /documentation/avfoundation/avassetwriterinputgroup/init(inputs:defaultinput:)
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinputgroup/init(inputs:defaultinput:)
kind: init
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# init(inputs:defaultInput:)

*Initializer*

Creates a group for the asset writer inputs.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
init(inputs: [AVAssetWriterInput], defaultInput: AVAssetWriterInput?)
```

## Parameters

- `inputs`: The inputs with tracks to arrange into a mutually exclusive group.
- `defaultInput`: The group’s default input.

## Discussion

When you add an input group to an asset writer, the system sets the default input’s [`marksOutputTrackAsEnabled`](../avassetwriterinput/marksoutputtrackasenabled.md) property value to [`true`](../../swift/true.md), and the value of the other inputs in the group to [`false`](../../swift/false.md).
