---
title: "captions"
path: /documentation/avfoundation/avcaptionrenderer/captions
url: https://developer.apple.com/documentation/avfoundation/avcaptionrenderer/captions
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# captions

*Instance Property*

The captions to render.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
var captions: [AVCaption] { get set }
```

## Discussion

This property value is an empty array if there are no captions for the system to render.

## See Also

### Configuring the renderer

- [`bounds`](bounds.md) — The drawing bounds of caption scenes.
