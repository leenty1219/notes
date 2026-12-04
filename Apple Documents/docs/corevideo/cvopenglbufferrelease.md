---
title: "CVOpenGLBufferRelease"
path: /documentation/corevideo/cvopenglbufferrelease
url: https://developer.apple.com/documentation/corevideo/cvopenglbufferrelease
kind: func
module: Core Video
platforms: "macOS 10.4+ (deprecated 10.14)"
---

# CVOpenGLBufferRelease

*Function*

Releases a Core Video OpenGL buffer.

**Availability:** macOS 10.4+ (deprecated 10.14)

```occ
extern void CVOpenGLBufferRelease(CVOpenGLBufferRef buffer);
```

## Parameters

- `buffer`: The OpenGL buffer that you want to release.

## Discussion

This function is equivalent to `CFRelease`, but is `NULL` safe.

## See Also

### Functions

- [`CVOpenGLBufferCreate(_:_:_:_:_:)`](cvopenglbuffercreate(__________)~54cfc5.md) — Creates a new Core Video OpenGL buffer that can be used for OpenGL rendering purposes *(deprecated)*
- [`CVOpenGLBufferAttach(_:_:_:_:_:)`](cvopenglbufferattach(__________)~fcf9b0.md) — Attaches an OpenGL context to a Core Video OpenGL buffer. *(deprecated)*
- [`CVOpenGLBufferGetAttributes(_:)`](cvopenglbuffergetattributes(__)~b79f4a.md) — Obtains the attributes of a Core Video OpenGL buffer. *(deprecated)*
- [`CVOpenGLBufferGetTypeID()`](cvopenglbuffergettypeid().md) — Obtains the Core Foundation type ID for the OpenGL buffer type. *(deprecated)*
- [`CVOpenGLBufferRetain`](cvopenglbufferretain.md) — Retains a Core Video OpenGL buffer. *(deprecated)*
