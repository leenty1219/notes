---
title: "CVOpenGLBufferRetain"
path: /documentation/corevideo/cvopenglbufferretain
url: https://developer.apple.com/documentation/corevideo/cvopenglbufferretain
kind: func
module: Core Video
platforms: "macOS 10.4+ (deprecated 10.14)"
---

# CVOpenGLBufferRetain

*Function*

Retains a Core Video OpenGL buffer.

**Availability:** macOS 10.4+ (deprecated 10.14)

```occ
extern CVOpenGLBufferRefCVOpenGLBufferRetain(CVOpenGLBufferRef buffer);
```

## Parameters

- `buffer`: The OpenGL Buffer that you want to retain.

## Return Value

For convenience, the OpenGL buffer that was retained.

## Discussion

This function is equivalent to `CFRetain`, but is `NULL` safe.

## See Also

### Functions

- [`CVOpenGLBufferCreate(_:_:_:_:_:)`](cvopenglbuffercreate(__________)~54cfc5.md) — Creates a new Core Video OpenGL buffer that can be used for OpenGL rendering purposes *(deprecated)*
- [`CVOpenGLBufferAttach(_:_:_:_:_:)`](cvopenglbufferattach(__________)~fcf9b0.md) — Attaches an OpenGL context to a Core Video OpenGL buffer. *(deprecated)*
- [`CVOpenGLBufferGetAttributes(_:)`](cvopenglbuffergetattributes(__)~b79f4a.md) — Obtains the attributes of a Core Video OpenGL buffer. *(deprecated)*
- [`CVOpenGLBufferGetTypeID()`](cvopenglbuffergettypeid().md) — Obtains the Core Foundation type ID for the OpenGL buffer type. *(deprecated)*
- [`CVOpenGLBufferRelease`](cvopenglbufferrelease.md) — Releases a Core Video OpenGL buffer. *(deprecated)*
