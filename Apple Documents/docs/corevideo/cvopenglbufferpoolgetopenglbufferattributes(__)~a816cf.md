---
title: "CVOpenGLBufferPoolGetOpenGLBufferAttributes(_:)"
path: /documentation/corevideo/cvopenglbufferpoolgetopenglbufferattributes(_:)
url: https://developer.apple.com/documentation/corevideo/cvopenglbufferpoolgetopenglbufferattributes(_:)
kind: func
module: Core Video
platforms: "macOS 10.4+ (deprecated 10.14)"
---

# CVOpenGLBufferPoolGetOpenGLBufferAttributes(_:)

*Function*

Returns the attributes of OpenGL buffers that will be created from a buffer pool.

**Availability:** macOS 10.4+ (deprecated 10.14)

```swift
func CVOpenGLBufferPoolGetOpenGLBufferAttributes(_ pool: CVOpenGLBufferPool) -> Unmanaged<CFDictionary>?
```

## Parameters

- `pool`: The OpenGL buffer pool containing the attributes to be retrieved.

## Return Value

The OpenGL buffer attributes Core Foundation dictionary, or `NULL` on failure.

## Discussion

You can use this function to obtain information about the OpenGL buffers that will be created from the buffer pool.

## See Also

### Functions

- [`CVOpenGLBufferPoolCreate(_:_:_:_:)`](cvopenglbufferpoolcreate(________)~ee8a12.md) — Creates a new OpenGL buffer pool. *(deprecated)*
- [`CVOpenGLBufferPoolCreateOpenGLBuffer(_:_:_:)`](cvopenglbufferpoolcreateopenglbuffer(______)~641225.md) — Creates a new OpenGL buffer from an OpenGL buffer pool. *(deprecated)*
- [`CVOpenGLBufferPoolGetAttributes(_:)`](cvopenglbufferpoolgetattributes(__)~ff60a6.md) — Returns the pool attributes dictionary for an Open GL buffer pool. *(deprecated)*
- [`CVOpenGLBufferPoolGetTypeID()`](cvopenglbufferpoolgettypeid().md) — Obtains the Core Foundation ID for the OpenGL buffer pool type. *(deprecated)*
