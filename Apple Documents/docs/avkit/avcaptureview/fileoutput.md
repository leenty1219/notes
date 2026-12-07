---
title: "fileOutput"
path: /documentation/avkit/avcaptureview/fileoutput
url: https://developer.apple.com/documentation/avkit/avcaptureview/fileoutput
kind: property
module: AVKit
platforms: "macOS 10.10+"
---

# fileOutput

*Instance Property*

The capture file output used to record media data.

**Availability:** macOS 10.10+

```swift
var fileOutput: AVCaptureFileOutput? { get }
```

## Discussion

The value of this property is the first capture file output object contained in the session’s [`outputs`](../../avfoundation/avcapturesession/outputs.md) array, or `nil` if it has no outputs. In the latter case, the capture view disables the start recording button. However, it may still enable the controls for choosing input sources.
