---
title: "renderContextChanged(_:)"
path: /documentation/avfoundation/avvideocompositing/rendercontextchanged(_:)
url: https://developer.apple.com/documentation/avfoundation/avvideocompositing/rendercontextchanged(_:)
kind: method
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# renderContextChanged(_:)

*Instance Method*

Tells the compositor that the composition changed render contexts.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
func renderContextChanged(_ newRenderContext: AVVideoCompositionRenderContext)
```

## Parameters

- `newRenderContext`: The new render context of the video composition.

## See Also

### Observing render context changes

- [`AVVideoCompositionRenderContext`](../avvideocompositionrendercontext.md) — An object that defines the context in which custom compositors render pixel buffers.
