---
title: "CVOpenGLTextureIsFlipped(_:)"
path: /documentation/corevideo/cvopengltextureisflipped(_:)
url: https://developer.apple.com/documentation/corevideo/cvopengltextureisflipped(_:)
kind: func
module: Core Video
platforms: "macOS 10.4+ (deprecated 10.14)"
---

# CVOpenGLTextureIsFlipped(_:)

*Function*

Determines whether an OpenGL texture is flipped vertically.

**Availability:** macOS 10.4+ (deprecated 10.14)

```swift
func CVOpenGLTextureIsFlipped(_ image: CVOpenGLTexture) -> Bool
```

## Parameters

- `image`: The Core Video OpenGL texture whose vertical orientation you want to determine.

## Return Value

Returns `true` if (0,0) in the texture is in the upper-left corner, and `false` if (0,0) is in the lower-left corner.

## Discussion

Quartz assumes a lower-left origin.

## See Also

### Inspecting Textures

- [`CVOpenGLTextureGetName(_:)`](cvopengltexturegetname(__)~dba196.md) — Returns the texture target name of a CoreVideo OpenGL texture. *(deprecated)*
- [`CVOpenGLTextureGetTarget(_:)`](cvopengltexturegettarget(__)~a00623.md) — Returns the texture target (for example, `GL_TEXTURE_2D`) of an OpenGL texture. *(deprecated)*
- [`CVOpenGLTextureGetCleanTexCoords(_:_:_:_:_:)`](cvopengltexturegetcleantexcoords(__________)~e181fe.md) — Returns the texture coordinates for the part of the image that should be displayed. *(deprecated)*
- [`CVOpenGLTextureGetTypeID()`](cvopengltexturegettypeid().md) — Obtains the Core Foundation ID for the Core Video OpenGL texture type. *(deprecated)*
