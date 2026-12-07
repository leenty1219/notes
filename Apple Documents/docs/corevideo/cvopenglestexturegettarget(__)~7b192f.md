---
title: "CVOpenGLESTextureGetTarget(_:)"
path: /documentation/corevideo/cvopenglestexturegettarget(_:)
url: https://developer.apple.com/documentation/corevideo/cvopenglestexturegettarget(_:)
kind: func
module: Core Video
platforms: "iOS 5.0+ (deprecated 12.0), iPadOS 5.0+ (deprecated 12.0), tvOS 9.0+ (deprecated 12.0)"
---

# CVOpenGLESTextureGetTarget(_:)

*Function*

Returns the texture target for a `CVOpenGLESTextureRef`.

**Availability:** iOS 5.0+ (deprecated 12.0), iPadOS 5.0+ (deprecated 12.0), tvOS 9.0+ (deprecated 12.0)

```swift
func CVOpenGLESTextureGetTarget(_ image: CVOpenGLESTexture) -> GLenum
```

## Parameters

- `image`: The OpenGLES texture-based image buffer whose target is desired.

## Return Value

An OpenGLES texture target, such as `GL_TEXTURE_2D`.

## See Also

### Inspecting Textures

- [`CVOpenGLESTextureGetName(_:)`](cvopenglestexturegetname(__)~14a80e.md) — Returns the texture target name for a `CVOpenGLESTextureRef`. *(deprecated)*
- [`CVOpenGLESTextureGetCleanTexCoords(_:_:_:_:_:)`](cvopenglestexturegetcleantexcoords(__________)~0fd9aa.md) — Returns convenient normalized texture coordinates for the part of the image that should be displayed. *(deprecated)*
- [`CVOpenGLESTextureIsFlipped(_:)`](cvopenglestextureisflipped(__)~20dff4.md) — Returns whether the image is flipped vertically or not. *(deprecated)*
- [`CVOpenGLESTextureGetTypeID()`](cvopenglestexturegettypeid().md) — Returns the Core Foundation type identifier for a Core Video texture-based image buffer. *(deprecated)*
