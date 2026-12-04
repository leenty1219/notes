---
title: "layers"
path: /documentation/avfoundation/avvideocompositioncoreanimationtool/configuration/layers
url: https://developer.apple.com/documentation/avfoundation/avvideocompositioncoreanimationtool/configuration/layers
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# layers

*Instance Property*

Layer(s) to contain the composited video frames. Frames are duplicated if there is more than one layer.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
var layers: [CALayer]
```

## See Also

### Inspecting the configuration

- [`containingLayer`](containinglayer.md) — Containing layer to be rendered into, producing the final frame.
