---
title: "bounds"
path: /documentation/avfoundation/avcaptionrenderer/bounds
url: https://developer.apple.com/documentation/avfoundation/avcaptionrenderer/bounds
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# bounds

*Instance Property*

The drawing bounds of caption scenes.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
var bounds: CGRect { get set }
```

## Discussion

Set this property value before drawing. The renderer uses the value in each call to [`render(in:for:)`](render(in_for_)~e4b164.md), until you change it to a new value.

## See Also

### Configuring the renderer

- [`captions`](captions.md) — The captions to render.
