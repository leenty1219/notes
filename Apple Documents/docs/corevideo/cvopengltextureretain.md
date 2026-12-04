---
title: "CVOpenGLTextureRetain"
path: /documentation/corevideo/cvopengltextureretain
url: https://developer.apple.com/documentation/corevideo/cvopengltextureretain
kind: func
module: Core Video
platforms: "macOS 10.4+ (deprecated 10.14)"
---

# CVOpenGLTextureRetain

*Function*

Retains a Core Video OpenGL texture.

**Availability:** macOS 10.4+ (deprecated 10.14)

```occ
extern CVOpenGLTextureRefCVOpenGLTextureRetain(CVOpenGLTextureRef texture);
```

## Parameters

- `texture`: The Core Video OpenGL texture that you want to retain.

## Return Value

For convenience, the Core Video OpenGL texture you want to retain.

## Discussion

This function is equivalent to `CFRetain`, but is `NULL` safe.

## See Also

### Retaining and Releasing Textures

- [`CVOpenGLTextureRelease`](cvopengltexturerelease.md) — Releases a Core Video OpenGL texture. *(deprecated)*
