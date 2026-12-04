---
title: "CVOpenGLESTextureGetCleanTexCoords(_:_:_:_:_:)"
path: /documentation/corevideo/cvopenglestexturegetcleantexcoords(_:_:_:_:_:)
url: https://developer.apple.com/documentation/corevideo/cvopenglestexturegetcleantexcoords(_:_:_:_:_:)
kind: func
module: Core Video
platforms: "iOS 5.0+ (deprecated 12.0), iPadOS 5.0+ (deprecated 12.0), tvOS 9.0+ (deprecated 12.0)"
---

# CVOpenGLESTextureGetCleanTexCoords(_:_:_:_:_:)

*Function*

Returns convenient normalized texture coordinates for the part of the image that should be displayed.

**Availability:** iOS 5.0+ (deprecated 12.0), iPadOS 5.0+ (deprecated 12.0), tvOS 9.0+ (deprecated 12.0)

```swift
func CVOpenGLESTextureGetCleanTexCoords(_ image: CVOpenGLESTexture, _ lowerLeft: UnsafeMutablePointer<GLfloat>, _ lowerRight: UnsafeMutablePointer<GLfloat>, _ upperRight: UnsafeMutablePointer<GLfloat>, _ upperLeft: UnsafeMutablePointer<GLfloat>)
```

## Parameters

- `image`: The OpenGLES texture-based image buffer whose normalized texture coordinates are desired.
- `lowerLeft`: An array of two `GLfloat`s where the `s` and `t` normalized texture coordinates of the lower left corner of the image will be stored.
- `lowerRight`: An array of two `GLfloat`s where the `s` and `t` normalized texture coordinates of the lower right corner of the image will be stored.
- `upperRight`: An array of two `GLfloat`s where the `s` and `t` normalized texture coordinates of the upper right corner of the image will be stored.
- `upperLeft`: An array of two `GLfloat`s where the `s` and `t` normalized texture coordinates of the upper left corner of the image will be stored.

## Discussion

This function automatically takes into account whether or not the texture is flipped.

## See Also

### Inspecting Textures

- [`CVOpenGLESTextureGetTarget(_:)`](cvopenglestexturegettarget(__)~7b192f.md) — Returns the texture target for a `CVOpenGLESTextureRef`. *(deprecated)*
- [`CVOpenGLESTextureGetName(_:)`](cvopenglestexturegetname(__)~14a80e.md) — Returns the texture target name for a `CVOpenGLESTextureRef`. *(deprecated)*
- [`CVOpenGLESTextureIsFlipped(_:)`](cvopenglestextureisflipped(__)~20dff4.md) — Returns whether the image is flipped vertically or not. *(deprecated)*
- [`CVOpenGLESTextureGetTypeID()`](cvopenglestexturegettypeid().md) — Returns the Core Foundation type identifier for a Core Video texture-based image buffer. *(deprecated)*
