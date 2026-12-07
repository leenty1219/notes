---
title: "CVOpenGLTextureGetName(_:)"
path: /documentation/corevideo/cvopengltexturegetname(_:)
url: https://developer.apple.com/documentation/corevideo/cvopengltexturegetname(_:)
kind: func
module: Core Video
platforms: "macOS 10.4+ (deprecated 10.14)"
---

# CVOpenGLTextureGetName(_:)

*Function*

Returns the texture target name of a CoreVideo OpenGL texture.

**Availability:** macOS 10.4+ (deprecated 10.14)

```swift
func CVOpenGLTextureGetName(_ image: CVOpenGLTexture) -> GLuint
```

## Parameters

- `image`: The Core Video OpenGL texture whose texture target name you want to obtain.

## Return Value

The target name of the texture.

## Discussion

See the [OpenGL specification](http://www.opengl.org/documentation/) for more information about texture targets.

## See Also

### Inspecting Textures

- [`CVOpenGLTextureGetTarget(_:)`](cvopengltexturegettarget(__)~a00623.md) — Returns the texture target (for example, `GL_TEXTURE_2D`) of an OpenGL texture. *(deprecated)*
- [`CVOpenGLTextureGetCleanTexCoords(_:_:_:_:_:)`](cvopengltexturegetcleantexcoords(__________)~e181fe.md) — Returns the texture coordinates for the part of the image that should be displayed. *(deprecated)*
- [`CVOpenGLTextureIsFlipped(_:)`](cvopengltextureisflipped(__)~bc291c.md) — Determines whether an OpenGL texture is flipped vertically. *(deprecated)*
- [`CVOpenGLTextureGetTypeID()`](cvopengltexturegettypeid().md) — Obtains the Core Foundation ID for the Core Video OpenGL texture type. *(deprecated)*
