---
title: "CVDisplayLinkSetCurrentCGDisplayFromOpenGLContext(_:_:_:)"
path: /documentation/corevideo/cvdisplaylinksetcurrentcgdisplayfromopenglcontext(_:_:_:)
url: https://developer.apple.com/documentation/corevideo/cvdisplaylinksetcurrentcgdisplayfromopenglcontext(_:_:_:)
kind: func
module: Core Video
platforms: "Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)"
---

# CVDisplayLinkSetCurrentCGDisplayFromOpenGLContext(_:_:_:)

*Function*

Selects the display link most optimal for the current renderer of an OpenGL context.

**Availability:** Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)

```swift
func CVDisplayLinkSetCurrentCGDisplayFromOpenGLContext(_ displayLink: CVDisplayLink, _ cglContext: CGLContextObj, _ cglPixelFormat: CGLPixelFormatObj) -> CVReturn
```

## Parameters

- `displayLink`: The display link whose current display is to be set.
- `cglContext`: The OpenGL context to retrieve the current renderer from.
- `cglPixelFormat`: The OpenGL pixel format used to create the passed-in OpenGL context.

## Return Value

A Core Video result code. See [Core Video Constants](core-video-constants.md) for possible values.

## Discussion

This function chooses the display with the lowest refresh rate.

## See Also

### Configuring Display Links

- [`CVDisplayLinkSetCurrentCGDisplay(_:_:)`](cvdisplaylinksetcurrentcgdisplay(____)~8a2993.md) — Sets the current display of a display link. *(deprecated)*
- [`CVDisplayLinkSetOutputCallback(_:_:_:)`](cvdisplaylinksetoutputcallback(______)~932530.md) — Sets the renderer output callback function. *(deprecated)*
- [`CVDisplayLinkSetOutputHandler(_:_:)`](cvdisplaylinksetoutputhandler(____)~78a64d.md) *(deprecated)*
- [`CVDisplayLinkOutputHandler`](cvdisplaylinkoutputhandler.md)
