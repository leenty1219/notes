---
title: "copyCGLPixelFormat(forDisplayMask:)"
path: /documentation/quartzcore/caopengllayer/copycglpixelformat(fordisplaymask:)
url: https://developer.apple.com/documentation/quartzcore/caopengllayer/copycglpixelformat(fordisplaymask:)
kind: method
module: Core Animation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.14)"
---

# copyCGLPixelFormat(forDisplayMask:)

*Instance Method*

Returns the OpenGL pixel format suitable for rendering to the set of displays specified by the display mask.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.14)

```swift
func copyCGLPixelFormat(forDisplayMask mask: UInt32) -> CGLPixelFormatObj
```

## Parameters

- `mask`: The display mask the OpenGL content will be rendered on.

## Discussion

This method is called when a pixel format object is needed for the receiver.  The default implementation returns a 32bpp fixed point pixelf format, with the `NoRecovery` and `Accelerated` flags set.

You should not call this method directly, it is intended to be overridden by subclasses.

## See Also

### Managing Pixel Format

- [`releaseCGLPixelFormat(_:)`](releasecglpixelformat(__)~82e862.md) — Releases the specified OpenGL pixel format object. *(deprecated)*
