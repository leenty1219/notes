---
title: "CVDisplayLinkOutputHandler"
path: /documentation/corevideo/cvdisplaylinkoutputhandler
url: https://developer.apple.com/documentation/corevideo/cvdisplaylinkoutputhandler
kind: typealias
module: Core Video
platforms: "Mac Catalyst 13.0+, macOS 10.4+"
---

# CVDisplayLinkOutputHandler

*Type Alias*

**Availability:** Mac Catalyst 13.0+, macOS 10.4+

```swift
typealias CVDisplayLinkOutputHandler = @Sendable (CVDisplayLink, UnsafePointer<CVTimeStamp>, UnsafePointer<CVTimeStamp>, CVOptionFlags, UnsafeMutablePointer<CVOptionFlags>) -> CVReturn
```

## See Also

### Configuring Display Links

- [`CVDisplayLinkSetCurrentCGDisplay(_:_:)`](cvdisplaylinksetcurrentcgdisplay(____)~8a2993.md) — Sets the current display of a display link. *(deprecated)*
- [`CVDisplayLinkSetCurrentCGDisplayFromOpenGLContext(_:_:_:)`](cvdisplaylinksetcurrentcgdisplayfromopenglcontext(______)~300ce4.md) — Selects the display link most optimal for the current renderer of an OpenGL context. *(deprecated)*
- [`CVDisplayLinkSetOutputCallback(_:_:_:)`](cvdisplaylinksetoutputcallback(______)~932530.md) — Sets the renderer output callback function. *(deprecated)*
- [`CVDisplayLinkSetOutputHandler(_:_:)`](cvdisplaylinksetoutputhandler(____)~78a64d.md) *(deprecated)*
