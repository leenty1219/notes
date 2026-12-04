---
title: "CVDisplayLinkSetCurrentCGDisplay(_:_:)"
path: /documentation/corevideo/cvdisplaylinksetcurrentcgdisplay(_:_:)
url: https://developer.apple.com/documentation/corevideo/cvdisplaylinksetcurrentcgdisplay(_:_:)
kind: func
module: Core Video
platforms: "Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)"
---

# CVDisplayLinkSetCurrentCGDisplay(_:_:)

*Function*

Sets the current display of a display link.

**Availability:** Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)

```swift
func CVDisplayLinkSetCurrentCGDisplay(_ displayLink: CVDisplayLink, _ displayID: CGDirectDisplayID) -> CVReturn
```

## Parameters

- `displayLink`: The display link whose display you want to set.
- `displayID`: The ID of the display to be set.

## Return Value

A Core Video result code. See [Core Video Constants](core-video-constants.md) for possible values.

## Discussion

Although it is safe to call this function on a running display link, a discontinuity may appear in the video timestamp.

## See Also

### Configuring Display Links

- [`CVDisplayLinkSetCurrentCGDisplayFromOpenGLContext(_:_:_:)`](cvdisplaylinksetcurrentcgdisplayfromopenglcontext(______)~300ce4.md) — Selects the display link most optimal for the current renderer of an OpenGL context. *(deprecated)*
- [`CVDisplayLinkSetOutputCallback(_:_:_:)`](cvdisplaylinksetoutputcallback(______)~932530.md) — Sets the renderer output callback function. *(deprecated)*
- [`CVDisplayLinkSetOutputHandler(_:_:)`](cvdisplaylinksetoutputhandler(____)~78a64d.md) *(deprecated)*
- [`CVDisplayLinkOutputHandler`](cvdisplaylinkoutputhandler.md)
