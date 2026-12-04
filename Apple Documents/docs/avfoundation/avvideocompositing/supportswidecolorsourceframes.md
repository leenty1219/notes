---
title: "supportsWideColorSourceFrames"
path: /documentation/avfoundation/avvideocompositing/supportswidecolorsourceframes
url: https://developer.apple.com/documentation/avfoundation/avvideocompositing/supportswidecolorsourceframes
kind: property
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+"
---

# supportsWideColorSourceFrames

*Instance Property*

A Boolean value that indicates whether the compositor handles source frames that contains wide color properties.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+

```swift
optional var supportsWideColorSourceFrames: Bool { get }
```

## Mentioned in

- [Tagging media with video color information](../tagging-media-with-video-color-information.md)

## See Also

### Inspecting processing requirements

- [`sourcePixelBufferAttributes`](sourcepixelbufferattributes.md) — The pixel buffer attributes that the compositor accepts for source frames.
- [`requiredPixelBufferAttributesForRenderContext`](requiredpixelbufferattributesforrendercontext.md) — The pixel buffer attributes that the compositor requires for pixel buffers that it creates.
- [`supportsHDRSourceFrames`](supportshdrsourceframes.md) — A Boolean value that indicates whether the compositor handles source frames that contain high dynamic range (HDR) properties.
- [`canConformColorOfSourceFrames`](canconformcolorofsourceframes.md) — A Boolean value that indicates whether the compositor conforms the color space of source frames to the composition color space.
- [`supportsSourceTaggedBuffers`](supportssourcetaggedbuffers.md)
