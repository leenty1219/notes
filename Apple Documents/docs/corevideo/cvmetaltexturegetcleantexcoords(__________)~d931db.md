---
title: "CVMetalTextureGetCleanTexCoords(_:_:_:_:_:)"
path: /documentation/corevideo/cvmetaltexturegetcleantexcoords(_:_:_:_:_:)
url: https://developer.apple.com/documentation/corevideo/cvmetaltexturegetcleantexcoords(_:_:_:_:_:)
kind: func
module: Core Video
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# CVMetalTextureGetCleanTexCoords(_:_:_:_:_:)

*Function*

Returns convenient normalized texture coordinates for the part of the image that should be displayed.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
func CVMetalTextureGetCleanTexCoords(_ image: CVMetalTexture, _ lowerLeft: UnsafeMutablePointer<Float>, _ lowerRight: UnsafeMutablePointer<Float>, _ upperRight: UnsafeMutablePointer<Float>, _ upperLeft: UnsafeMutablePointer<Float>)
```

## Parameters

- `image`: A CoreVideo Metal texture-based image buffer.
- `lowerLeft`: An array that holds two `float` values. Upon return, the array contains the `s` and `t` texture coordinates for the lower left corner of the image.
- `lowerRight`: An array that holds two `float` values. Upon return, the array contains the `s` and `t` texture coordinates for the lower right corner of the image.
- `upperRight`: An array that holds two `float` values. Upon return, the array contains the `s` and `t` texture coordinates for the upper right corner of the image.
- `upperLeft`: An array that holds two `float` values. Upon return, the array contains the `s` and `t` texture coordinates for the upper left corner of the image.

## Discussion

This function automatically takes into account whether or not the texture is flipped.

## See Also

### Inspecting Textures

- [`CVMetalTextureGetTexture(_:)`](cvmetaltexturegettexture(__)~f03d74.md) — Returns the Metal texture object for the image buffer.
- [`CVMetalTextureIsFlipped(_:)`](cvmetaltextureisflipped(__)~8c6290.md) — Returns a Boolean value indicating whether the texture image is vertically flipped.
- [`CVMetalTextureGetTypeID()`](cvmetaltexturegettypeid().md) — Returns the Core Foundation type identifier for a CoreVideo Metal texture-based image buffer.
