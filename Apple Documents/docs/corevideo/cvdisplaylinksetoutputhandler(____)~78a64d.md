---
title: "CVDisplayLinkSetOutputHandler(_:_:)"
path: /documentation/corevideo/cvdisplaylinksetoutputhandler(_:_:)
url: https://developer.apple.com/documentation/corevideo/cvdisplaylinksetoutputhandler(_:_:)
kind: func
module: Core Video
platforms: "Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)"
---

# CVDisplayLinkSetOutputHandler(_:_:)

*Function*

**Availability:** Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)

```swift
func CVDisplayLinkSetOutputHandler(_ displayLink: CVDisplayLink, _ handler: @escaping CVDisplayLinkOutputHandler) -> CVReturn
```

## See Also

### Configuring Display Links

- [`CVDisplayLinkSetCurrentCGDisplay(_:_:)`](cvdisplaylinksetcurrentcgdisplay(____)~8a2993.md) — Sets the current display of a display link. *(deprecated)*
- [`CVDisplayLinkSetCurrentCGDisplayFromOpenGLContext(_:_:_:)`](cvdisplaylinksetcurrentcgdisplayfromopenglcontext(______)~300ce4.md) — Selects the display link most optimal for the current renderer of an OpenGL context. *(deprecated)*
- [`CVDisplayLinkSetOutputCallback(_:_:_:)`](cvdisplaylinksetoutputcallback(______)~932530.md) — Sets the renderer output callback function. *(deprecated)*
- [`CVDisplayLinkOutputHandler`](cvdisplaylinkoutputhandler.md)
