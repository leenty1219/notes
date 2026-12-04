---
title: "releaseCGLContext(_:)"
path: /documentation/quartzcore/caopengllayer/releasecglcontext(_:)
url: https://developer.apple.com/documentation/quartzcore/caopengllayer/releasecglcontext(_:)
kind: method
module: Core Animation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.14)"
---

# releaseCGLContext(_:)

*Instance Method*

Releases the specified rendering context.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.14)

```swift
func releaseCGLContext(_ ctx: CGLContextObj)
```

## Parameters

- `ctx`: The rendering context to release.

## Discussion

This method is called when the OpenGL context that was previously returned by [`copyCGLContext(forPixelFormat:)`](copycglcontext(forpixelformat_)~3c5a2b.md) is no longer needed.

You should not call this method directly, it is intended to be overridden by subclasses.

## See Also

### Managing the Rendering Context

- [`copyCGLContext(forPixelFormat:)`](copycglcontext(forpixelformat_)~3c5a2b.md) — Returns the rendering context the receiver requires for the specified pixel format. *(deprecated)*
