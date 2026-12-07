---
title: "CVOpenGLTextureGetTarget(_:)"
path: /documentation/corevideo/cvopengltexturegettarget(_:)
url: https://developer.apple.com/documentation/corevideo/cvopengltexturegettarget(_:)
kind: func
module: Core Video
platforms: "macOS 10.4+ (deprecated 10.14)"
---

# CVOpenGLTextureGetTarget(_:)

*Function*

Returns the texture target (for example, `GL_TEXTURE_2D`) of an OpenGL texture.

**Availability:** macOS 10.4+ (deprecated 10.14)

```swift
func CVOpenGLTextureGetTarget(_ image: CVOpenGLTexture) -> GLenum
```

## Parameters

- `image`: The Core Video OpenGL texture whose target you want to obtain.

## Return Value

The OpenGL texture target.

## Discussion

See the [OpenGL specification](http://www.opengl.org/documentation/) for more information about texture targets.

## See Also

### Inspecting Textures

- [`CVOpenGLTextureGetName(_:)`](cvopengltexturegetname(__)~dba196.md) — Returns the texture target name of a CoreVideo OpenGL texture. *(deprecated)*
- [`CVOpenGLTextureGetCleanTexCoords(_:_:_:_:_:)`](cvopengltexturegetcleantexcoords(__________)~e181fe.md) — Returns the texture coordinates for the part of the image that should be displayed. *(deprecated)*
- [`CVOpenGLTextureIsFlipped(_:)`](cvopengltextureisflipped(__)~bc291c.md) — Determines whether an OpenGL texture is flipped vertically. *(deprecated)*
- [`CVOpenGLTextureGetTypeID()`](cvopengltexturegettypeid().md) — Obtains the Core Foundation ID for the Core Video OpenGL texture type. *(deprecated)*
