---
title: "releaseCGLPixelFormat(_:)"
path: /documentation/quartzcore/caopengllayer/releasecglpixelformat(_:)
url: https://developer.apple.com/documentation/quartzcore/caopengllayer/releasecglpixelformat(_:)
kind: method
module: Core Animation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.14)"
---

# releaseCGLPixelFormat(_:)

*Instance Method*

Releases the specified OpenGL pixel format object.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.14)

```swift
func releaseCGLPixelFormat(_ pf: CGLPixelFormatObj)
```

## Parameters

- `pf`: The pixel format object to release.

## Discussion

This method is called when the OpenGL pixel format that was previously returned by [`copyCGLContext(forPixelFormat:)`](copycglcontext(forpixelformat_)~3c5a2b.md).

You should not call this method directly, it is intended to be overridden by subclasses.

## See Also

### Managing Pixel Format

- [`copyCGLPixelFormat(forDisplayMask:)`](copycglpixelformat(fordisplaymask_)~54d81f.md) — Returns the OpenGL pixel format suitable for rendering to the set of displays specified by the display mask. *(deprecated)*
