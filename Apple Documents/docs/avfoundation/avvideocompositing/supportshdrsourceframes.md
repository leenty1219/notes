---
title: "supportsHDRSourceFrames"
path: /documentation/avfoundation/avvideocompositing/supportshdrsourceframes
url: https://developer.apple.com/documentation/avfoundation/avvideocompositing/supportshdrsourceframes
kind: property
module: AVFoundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# supportsHDRSourceFrames

*Instance Property*

A Boolean value that indicates whether the compositor handles source frames that contain high dynamic range (HDR) properties.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
optional var supportsHDRSourceFrames: Bool { get }
```

## See Also

### Inspecting processing requirements

- [`sourcePixelBufferAttributes`](sourcepixelbufferattributes.md) — The pixel buffer attributes that the compositor accepts for source frames.
- [`requiredPixelBufferAttributesForRenderContext`](requiredpixelbufferattributesforrendercontext.md) — The pixel buffer attributes that the compositor requires for pixel buffers that it creates.
- [`supportsWideColorSourceFrames`](supportswidecolorsourceframes.md) — A Boolean value that indicates whether the compositor handles source frames that contains wide color properties.
- [`canConformColorOfSourceFrames`](canconformcolorofsourceframes.md) — A Boolean value that indicates whether the compositor conforms the color space of source frames to the composition color space.
- [`supportsSourceTaggedBuffers`](supportssourcetaggedbuffers.md)
