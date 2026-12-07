---
title: "copyCGLContext(forPixelFormat:)"
path: /documentation/quartzcore/caopengllayer/copycglcontext(forpixelformat:)
url: https://developer.apple.com/documentation/quartzcore/caopengllayer/copycglcontext(forpixelformat:)
kind: method
module: Core Animation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.14)"
---

# copyCGLContext(forPixelFormat:)

*Instance Method*

Returns the rendering context the receiver requires for the specified pixel format.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.14)

```swift
func copyCGLContext(forPixelFormat pf: CGLPixelFormatObj) -> CGLContextObj
```

## Parameters

- `pf`: The pixel format for the rendering context.

## Return Value

A new `CGLContext` with renderers for `pixelFormat`.

## Discussion

This method is called when a rendering context is needed by the receiver. The default implementation allocates a new context with a null share context.

You should not call this method directly, it is intended to be overridden by subclasses.

## See Also

### Managing the Rendering Context

- [`releaseCGLContext(_:)`](releasecglcontext(__)~724fda.md) — Releases the specified rendering context. *(deprecated)*
