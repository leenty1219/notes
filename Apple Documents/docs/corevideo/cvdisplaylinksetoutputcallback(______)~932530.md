---
title: "CVDisplayLinkSetOutputCallback(_:_:_:)"
path: /documentation/corevideo/cvdisplaylinksetoutputcallback(_:_:_:)
url: https://developer.apple.com/documentation/corevideo/cvdisplaylinksetoutputcallback(_:_:_:)
kind: func
module: Core Video
platforms: "Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)"
---

# CVDisplayLinkSetOutputCallback(_:_:_:)

*Function*

Sets the renderer output callback function.

**Availability:** Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)

```swift
func CVDisplayLinkSetOutputCallback(_ displayLink: CVDisplayLink, _ callback: CVDisplayLinkOutputCallback?, _ userInfo: UnsafeMutableRawPointer?) -> CVReturn
```

## Parameters

- `displayLink`: The display link whose output callback you want to set.
- `callback`: The callback function to set for this display link. See [`CVDisplayLinkOutputCallback`](cvdisplaylinkoutputcallback.md) for more information about implementing this function.
- `userInfo`: A pointer to user data.

## Return Value

A Core Video result code. See [Core Video Constants](core-video-constants.md) for possible values.

## Discussion

The display link invokes this callback whenever it wants you to output a frame.

## See Also

### Configuring Display Links

- [`CVDisplayLinkSetCurrentCGDisplay(_:_:)`](cvdisplaylinksetcurrentcgdisplay(____)~8a2993.md) — Sets the current display of a display link. *(deprecated)*
- [`CVDisplayLinkSetCurrentCGDisplayFromOpenGLContext(_:_:_:)`](cvdisplaylinksetcurrentcgdisplayfromopenglcontext(______)~300ce4.md) — Selects the display link most optimal for the current renderer of an OpenGL context. *(deprecated)*
- [`CVDisplayLinkSetOutputHandler(_:_:)`](cvdisplaylinksetoutputhandler(____)~78a64d.md) *(deprecated)*
- [`CVDisplayLinkOutputHandler`](cvdisplaylinkoutputhandler.md)
