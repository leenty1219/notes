---
title: "generateInitialTimecode()"
path: /documentation/avfoundation/avcapturetimecodegenerator/generateinitialtimecode()
url: https://developer.apple.com/documentation/avfoundation/avcapturetimecodegenerator/generateinitialtimecode()
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# generateInitialTimecode()

*Instance Method*

Generates an initial timecode intended to be the first in a sequence.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
func generateInitialTimecode() -> AVCaptureTimecode
```

## Return Value

A populated [`AVCaptureTimecode`](../avcapturetimecode.md) structure.
