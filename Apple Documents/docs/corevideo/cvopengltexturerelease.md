---
title: "CVOpenGLTextureRelease"
path: /documentation/corevideo/cvopengltexturerelease
url: https://developer.apple.com/documentation/corevideo/cvopengltexturerelease
kind: func
module: Core Video
platforms: "macOS 10.4+ (deprecated 10.14)"
---

# CVOpenGLTextureRelease

*Function*

Releases a Core Video OpenGL texture.

**Availability:** macOS 10.4+ (deprecated 10.14)

```occ
extern void CVOpenGLTextureRelease(CVOpenGLTextureRef texture);
```

## Parameters

- `texture`: The Core Video OpenGL texture that you want to release.

## Discussion

This function is equivalent to `CFRelease`, but is `NULL` safe.

## See Also

### Retaining and Releasing Textures

- [`CVOpenGLTextureRetain`](cvopengltextureretain.md) — Retains a Core Video OpenGL texture. *(deprecated)*
