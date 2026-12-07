---
title: "CVPixelBufferPool"
path: /documentation/corevideo/cvpixelbufferpool-77o
url: https://developer.apple.com/documentation/corevideo/cvpixelbufferpool-77o
kind: collectionGroup
module: Core Video
---

# CVPixelBufferPool

*API Collection*

A utility object for managing a recyclable set of pixel buffer objects.

## Topics

### Creating pools

- [`CVPixelBufferPoolCreate(_:_:_:_:)`](cvpixelbufferpoolcreate(________)~dccc33.md) — Creates a pixel buffer pool using the allocator and attributes that you specify.
- [`CVPixelBufferPoolCreatePixelBuffer(_:_:_:)`](cvpixelbufferpoolcreatepixelbuffer(______)~af634f.md) — Creates a pixel buffer from a pixel buffer pool, using the allocator that you specify.
- [`CVPixelBufferPoolCreatePixelBufferWithAuxAttributes(_:_:_:_:)`](cvpixelbufferpoolcreatepixelbufferwithauxattributes(________)~3de7f1.md) — Creates a new pixel buffer with auxiliary attributes from the pool.

### Flushing pools

- [`CVPixelBufferPoolFlush(_:_:)`](cvpixelbufferpoolflush(____)~fe2ba6.md) — Frees pixel buffers from the pool based on the options that you specify.

### Inspecting pools

- [`CVPixelBufferPoolGetAttributes(_:)`](cvpixelbufferpoolgetattributes(__)~7518ff.md) — The pool attributes dictionary for a pixel buffer pool.
- [`CVPixelBufferPoolGetPixelBufferAttributes(_:)`](cvpixelbufferpoolgetpixelbufferattributes(__)~ff80f7.md) — The attributes of pixel buffers which the system creates using the pool you specify.
- [`CVPixelBufferPoolGetTypeID()`](cvpixelbufferpoolgettypeid().md) — Returns the Core Foundation type identifier of the pixel buffer pool type.

### Data types

- [`CVPixelBufferPool`](cvpixelbufferpool.md) — A reference to a pixel buffer pool object.
- [`CVPixelBufferPoolFlushFlags`](cvpixelbufferpoolflushflags.md) — The flags to pass to flush the pool.

### Constants

- [`kCVPixelBufferPoolMinimumBufferCountKey`](kcvpixelbufferpoolminimumbuffercountkey.md) — The key that sets the minimum number of pixel buffers in the pool.
- [`kCVPixelBufferPoolMaximumBufferAgeKey`](kcvpixelbufferpoolmaximumbufferagekey.md) — The key that sets how long the pool keeps an unused buffer before it ages out.
- [`kCVPixelBufferPoolAllocationThresholdKey`](kcvpixelbufferpoolallocationthresholdkey.md) — The key that limits the number of pixel buffers the pool allocates.

### Notifications

- [`kCVPixelBufferPoolFreeBufferNotification`](kcvpixelbufferpoolfreebuffernotification.md) — A notification that the system posts if a buffer becomes available after it fails to create a pixel buffer with auxiliary attributes because it exceeded the threshold you specified.

## See Also

### Related Documentation

- [Core Video Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/CoreVideo/CVProg_Intro/CVProg_Intro.html#//apple_ref/doc/uid/TP40001536)

### Data Processing

- [CVBuffer](cvbuffer-nfm.md) — An abstract base class that defines how to interact with data buffers.
- [CVImageBuffer](cvimagebuffer-q40.md) — An interface for managing different types of image data.
- [CVPixelBuffer](cvpixelbuffer-q2e.md) — An image buffer that holds pixels in main memory.
- [CVPixelFormatDescription](cvpixelformatdescription-42p.md) — An API that provides functions and types for defining custom pixel formats.
