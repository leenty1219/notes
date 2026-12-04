---
title: "CVOpenGLBufferPoolRetain"
path: /documentation/corevideo/cvopenglbufferpoolretain
url: https://developer.apple.com/documentation/corevideo/cvopenglbufferpoolretain
kind: func
module: Core Video
platforms: "macOS 10.4+ (deprecated 10.14)"
---

# CVOpenGLBufferPoolRetain

*Function*

Retains an OpenGL buffer pool.

**Availability:** macOS 10.4+ (deprecated 10.14)

```occ
extern CVOpenGLBufferPoolRefCVOpenGLBufferPoolRetain(CVOpenGLBufferPoolRef openGLBufferPool);
```

## Parameters

- `openGLBufferPool`: The OpenGL buffer pool that you want to retain.

## Return Value

For convenience, the same buffer pool object you wanted to retain.

## Discussion

This function is equivalent to `CFRetain`, but is `NULL` safe.

## See Also

### Functions

- [`CVOpenGLBufferPoolCreate(_:_:_:_:)`](cvopenglbufferpoolcreate(________)~ee8a12.md) — Creates a new OpenGL buffer pool. *(deprecated)*
- [`CVOpenGLBufferPoolCreateOpenGLBuffer(_:_:_:)`](cvopenglbufferpoolcreateopenglbuffer(______)~641225.md) — Creates a new OpenGL buffer from an OpenGL buffer pool. *(deprecated)*
- [`CVOpenGLBufferPoolGetAttributes(_:)`](cvopenglbufferpoolgetattributes(__)~ff60a6.md) — Returns the pool attributes dictionary for an Open GL buffer pool. *(deprecated)*
- [`CVOpenGLBufferPoolGetOpenGLBufferAttributes(_:)`](cvopenglbufferpoolgetopenglbufferattributes(__)~a816cf.md) — Returns the attributes of OpenGL buffers that will be created from a buffer pool. *(deprecated)*
- [`CVOpenGLBufferPoolGetTypeID()`](cvopenglbufferpoolgettypeid().md) — Obtains the Core Foundation ID for the OpenGL buffer pool type. *(deprecated)*
- [`CVOpenGLBufferPoolRelease`](cvopenglbufferpoolrelease.md) — Releases an OpenGL buffer pool. *(deprecated)*
