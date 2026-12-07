---
title: "CVOpenGLESTextureIsFlipped(_:)"
path: /documentation/corevideo/cvopenglestextureisflipped(_:)
url: https://developer.apple.com/documentation/corevideo/cvopenglestextureisflipped(_:)
kind: func
module: Core Video
platforms: "iOS 5.0+ (deprecated 12.0), iPadOS 5.0+ (deprecated 12.0), tvOS 9.0+ (deprecated 12.0)"
---

# CVOpenGLESTextureIsFlipped(_:)

*Function*

Returns whether the image is flipped vertically or not.

**Availability:** iOS 5.0+ (deprecated 12.0), iPadOS 5.0+ (deprecated 12.0), tvOS 9.0+ (deprecated 12.0)

```swift
func CVOpenGLESTextureIsFlipped(_ image: CVOpenGLESTexture) -> Bool
```

## Parameters

- `image`: The OpenGLES texture-based image buffer whose orientation is desired.

## Return Value

`True` if `{0,0}` represents the upper left of the texture; otherwise `False` if `{0,0}` represents the lower left of the texture.

## See Also

### Inspecting Textures

- [`CVOpenGLESTextureGetTarget(_:)`](cvopenglestexturegettarget(__)~7b192f.md) — Returns the texture target for a `CVOpenGLESTextureRef`. *(deprecated)*
- [`CVOpenGLESTextureGetName(_:)`](cvopenglestexturegetname(__)~14a80e.md) — Returns the texture target name for a `CVOpenGLESTextureRef`. *(deprecated)*
- [`CVOpenGLESTextureGetCleanTexCoords(_:_:_:_:_:)`](cvopenglestexturegetcleantexcoords(__________)~0fd9aa.md) — Returns convenient normalized texture coordinates for the part of the image that should be displayed. *(deprecated)*
- [`CVOpenGLESTextureGetTypeID()`](cvopenglestexturegettypeid().md) — Returns the Core Foundation type identifier for a Core Video texture-based image buffer. *(deprecated)*
