---
title: "CVOpenGLESTextureGetName(_:)"
path: /documentation/corevideo/cvopenglestexturegetname(_:)
url: https://developer.apple.com/documentation/corevideo/cvopenglestexturegetname(_:)
kind: func
module: Core Video
platforms: "iOS 5.0+ (deprecated 12.0), iPadOS 5.0+ (deprecated 12.0), tvOS 9.0+ (deprecated 12.0)"
---

# CVOpenGLESTextureGetName(_:)

*Function*

Returns the texture target name for a `CVOpenGLESTextureRef`.

**Availability:** iOS 5.0+ (deprecated 12.0), iPadOS 5.0+ (deprecated 12.0), tvOS 9.0+ (deprecated 12.0)

```swift
func CVOpenGLESTextureGetName(_ image: CVOpenGLESTexture) -> GLuint
```

## Parameters

- `image`: The OpenGLES texture-based image buffer whose target name is desired.

## Return Value

An OpenGLES texture target name associated with the texture referenced by the `image` parameter.

## See Also

### Inspecting Textures

- [`CVOpenGLESTextureGetTarget(_:)`](cvopenglestexturegettarget(__)~7b192f.md) — Returns the texture target for a `CVOpenGLESTextureRef`. *(deprecated)*
- [`CVOpenGLESTextureGetCleanTexCoords(_:_:_:_:_:)`](cvopenglestexturegetcleantexcoords(__________)~0fd9aa.md) — Returns convenient normalized texture coordinates for the part of the image that should be displayed. *(deprecated)*
- [`CVOpenGLESTextureIsFlipped(_:)`](cvopenglestextureisflipped(__)~20dff4.md) — Returns whether the image is flipped vertically or not. *(deprecated)*
- [`CVOpenGLESTextureGetTypeID()`](cvopenglestexturegettypeid().md) — Returns the Core Foundation type identifier for a Core Video texture-based image buffer. *(deprecated)*
