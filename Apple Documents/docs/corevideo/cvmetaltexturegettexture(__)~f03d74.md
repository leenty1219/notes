---
title: "CVMetalTextureGetTexture(_:)"
path: /documentation/corevideo/cvmetaltexturegettexture(_:)
url: https://developer.apple.com/documentation/corevideo/cvmetaltexturegettexture(_:)
kind: func
module: Core Video
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# CVMetalTextureGetTexture(_:)

*Function*

Returns the Metal texture object for the image buffer.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
func CVMetalTextureGetTexture(_ image: CVMetalTexture) -> (any MTLTexture)?
```

## Parameters

- `image`: A CoreVideo Metal texture-based image buffer.

## Return Value

The [`MTLTexture`](../metal/mtltexture.md) object corresponding to the image buffer.

## See Also

### Inspecting Textures

- [`CVMetalTextureGetCleanTexCoords(_:_:_:_:_:)`](cvmetaltexturegetcleantexcoords(__________)~d931db.md) — Returns convenient normalized texture coordinates for the part of the image that should be displayed.
- [`CVMetalTextureIsFlipped(_:)`](cvmetaltextureisflipped(__)~8c6290.md) — Returns a Boolean value indicating whether the texture image is vertically flipped.
- [`CVMetalTextureGetTypeID()`](cvmetaltexturegettypeid().md) — Returns the Core Foundation type identifier for a CoreVideo Metal texture-based image buffer.
