---
title: "CVMetalTextureGetTypeID()"
path: /documentation/corevideo/cvmetaltexturegettypeid()
url: https://developer.apple.com/documentation/corevideo/cvmetaltexturegettypeid()
kind: func
module: Core Video
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# CVMetalTextureGetTypeID()

*Function*

Returns the Core Foundation type identifier for a CoreVideo Metal texture-based image buffer.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
func CVMetalTextureGetTypeID() -> CFTypeID
```

## Return Value

The Core Foundation type identifier for the `CVMetalTextureRef` type.

## See Also

### Related Documentation

- [Metal Programming Guide](https://developer.apple.com/library/archive/documentation/Miscellaneous/Conceptual/MetalProgrammingGuide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40014221)
- [`Metal`](../metal.md) — Render advanced 3D graphics and compute data in parallel with graphics processors.

### Inspecting Textures

- [`CVMetalTextureGetTexture(_:)`](cvmetaltexturegettexture(__)~f03d74.md) — Returns the Metal texture object for the image buffer.
- [`CVMetalTextureGetCleanTexCoords(_:_:_:_:_:)`](cvmetaltexturegetcleantexcoords(__________)~d931db.md) — Returns convenient normalized texture coordinates for the part of the image that should be displayed.
- [`CVMetalTextureIsFlipped(_:)`](cvmetaltextureisflipped(__)~8c6290.md) — Returns a Boolean value indicating whether the texture image is vertically flipped.
