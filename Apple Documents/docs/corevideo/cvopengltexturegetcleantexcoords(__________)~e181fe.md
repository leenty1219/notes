---
title: "CVOpenGLTextureGetCleanTexCoords(_:_:_:_:_:)"
path: /documentation/corevideo/cvopengltexturegetcleantexcoords(_:_:_:_:_:)
url: https://developer.apple.com/documentation/corevideo/cvopengltexturegetcleantexcoords(_:_:_:_:_:)
kind: func
module: Core Video
platforms: "macOS 10.4+ (deprecated 10.14)"
---

# CVOpenGLTextureGetCleanTexCoords(_:_:_:_:_:)

*Function*

Returns the texture coordinates for the part of the image that should be displayed.

**Availability:** macOS 10.4+ (deprecated 10.14)

```swift
func CVOpenGLTextureGetCleanTexCoords(_ image: CVOpenGLTexture, _ lowerLeft: UnsafeMutablePointer<GLfloat>, _ lowerRight: UnsafeMutablePointer<GLfloat>, _ upperRight: UnsafeMutablePointer<GLfloat>, _ upperLeft: UnsafeMutablePointer<GLfloat>)
```

## Parameters

- `image`: The Core Video OpenGL texture whose clean tex coordinates you want to obtain.
- `lowerLeft`: On output, the `GLFloat` array holds the *s* and *t* texture coordinates of the lower-left corner of the image.
- `lowerRight`: On output, the `GLFloat` array holds the *s* and *t* texture coordinates of the lower-right corner of the image.
- `upperRight`: On output, the `GLFloat` array holds the *s* and *t* texture coordinates of the upper-right corner of the image.
- `upperLeft`: On output, the `GLFloat` array holds the *s* and *t* texture coordinates of the upper-left corner of the image.

## Discussion

This function automatically takes into account whether or not the texture is flipped.

## See Also

### Related Documentation

- [Core Video Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/CoreVideo/CVProg_Intro/CVProg_Intro.html#//apple_ref/doc/uid/TP40001536)

### Inspecting Textures

- [`CVOpenGLTextureGetName(_:)`](cvopengltexturegetname(__)~dba196.md) — Returns the texture target name of a CoreVideo OpenGL texture. *(deprecated)*
- [`CVOpenGLTextureGetTarget(_:)`](cvopengltexturegettarget(__)~a00623.md) — Returns the texture target (for example, `GL_TEXTURE_2D`) of an OpenGL texture. *(deprecated)*
- [`CVOpenGLTextureIsFlipped(_:)`](cvopengltextureisflipped(__)~bc291c.md) — Determines whether an OpenGL texture is flipped vertically. *(deprecated)*
- [`CVOpenGLTextureGetTypeID()`](cvopengltexturegettypeid().md) — Obtains the Core Foundation ID for the Core Video OpenGL texture type. *(deprecated)*
