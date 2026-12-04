---
title: "minimumFocusDistance"
path: /documentation/avfoundation/avcapturedevice/minimumfocusdistance
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/minimumfocusdistance
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+"
---

# minimumFocusDistance

*Instance Property*

The capture device’s minimum focus distance in millimeters.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+

```swift
var minimumFocusDistance: Int { get }
```

## Discussion

For virtual cameras, like [`builtInDualCamera`](devicetype-swift.struct/builtindualcamera.md) or [`builtInTripleCamera`](devicetype-swift.struct/builtintriplecamera.md), this value represents the smallest minimum focus distance of the autofocus-capable cameras that it sources.

This value is `-1` if the distance is unknown.
