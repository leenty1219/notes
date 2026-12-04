---
title: "CVOpenGLTextureGetTypeID()"
path: /documentation/corevideo/cvopengltexturegettypeid()
url: https://developer.apple.com/documentation/corevideo/cvopengltexturegettypeid()
kind: func
module: Core Video
platforms: "macOS 10.4+ (deprecated 10.14)"
---

# CVOpenGLTextureGetTypeID()

*Function*

Obtains the Core Foundation ID for the Core Video OpenGL texture type.

**Availability:** macOS 10.4+ (deprecated 10.14)

```swift
func CVOpenGLTextureGetTypeID() -> CFTypeID
```

## Return Value

The Core Foundation ID for this type.

## See Also

### Inspecting Textures

- [`CVOpenGLTextureGetName(_:)`](cvopengltexturegetname(__)~dba196.md) — Returns the texture target name of a CoreVideo OpenGL texture. *(deprecated)*
- [`CVOpenGLTextureGetTarget(_:)`](cvopengltexturegettarget(__)~a00623.md) — Returns the texture target (for example, `GL_TEXTURE_2D`) of an OpenGL texture. *(deprecated)*
- [`CVOpenGLTextureGetCleanTexCoords(_:_:_:_:_:)`](cvopengltexturegetcleantexcoords(__________)~e181fe.md) — Returns the texture coordinates for the part of the image that should be displayed. *(deprecated)*
- [`CVOpenGLTextureIsFlipped(_:)`](cvopengltextureisflipped(__)~bc291c.md) — Determines whether an OpenGL texture is flipped vertically. *(deprecated)*
