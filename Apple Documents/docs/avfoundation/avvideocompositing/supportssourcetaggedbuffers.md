---
title: "supportsSourceTaggedBuffers"
path: /documentation/avfoundation/avvideocompositing/supportssourcetaggedbuffers
url: https://developer.apple.com/documentation/avfoundation/avvideocompositing/supportssourcetaggedbuffers
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# supportsSourceTaggedBuffers

*Instance Property*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
optional var supportsSourceTaggedBuffers: Bool { get }
```

## See Also

### Inspecting processing requirements

- [`sourcePixelBufferAttributes`](sourcepixelbufferattributes.md) — The pixel buffer attributes that the compositor accepts for source frames.
- [`requiredPixelBufferAttributesForRenderContext`](requiredpixelbufferattributesforrendercontext.md) — The pixel buffer attributes that the compositor requires for pixel buffers that it creates.
- [`supportsHDRSourceFrames`](supportshdrsourceframes.md) — A Boolean value that indicates whether the compositor handles source frames that contain high dynamic range (HDR) properties.
- [`supportsWideColorSourceFrames`](supportswidecolorsourceframes.md) — A Boolean value that indicates whether the compositor handles source frames that contains wide color properties.
- [`canConformColorOfSourceFrames`](canconformcolorofsourceframes.md) — A Boolean value that indicates whether the compositor conforms the color space of source frames to the composition color space.
