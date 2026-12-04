---
title: "CVDisplayLink"
path: /documentation/corevideo/cvdisplaylink-k0k
url: https://developer.apple.com/documentation/corevideo/cvdisplaylink-k0k
kind: collectionGroup
module: Core Video
---

# CVDisplayLink

*API Collection*

A high-priority thread that notifies your app when a given display will need each frame.

## Overview

A Core Video display link provides a separate high-priority thread to notify your application when a given display will need each frame. You can use a display link to easily synchronize with the refresh rate of a display. The display link API uses the Core Foundation class system internally to provide reference counting behavior and other useful properties.

## Topics

### Creating Display Links

- [`CVDisplayLinkCreateWithCGDisplay(_:_:)`](cvdisplaylinkcreatewithcgdisplay(____)~71f93d.md) — Creates a display link for a single display. *(deprecated)*
- [`CVDisplayLinkCreateWithCGDisplays(_:_:_:)`](cvdisplaylinkcreatewithcgdisplays(______)~a130e8.md) — Creates a display link for an array of displays. *(deprecated)*
- [`CVDisplayLinkCreateWithActiveCGDisplays(_:)`](cvdisplaylinkcreatewithactivecgdisplays(__)~c6bdfa.md) — Creates a display link capable of being used with all active displays. *(deprecated)*
- [`CVDisplayLinkCreateWithOpenGLDisplayMask(_:_:)`](cvdisplaylinkcreatewithopengldisplaymask(____)~6362b5.md) — Creates a display link from an OpenGL display mask. *(deprecated)*

### Configuring Display Links

- [`CVDisplayLinkSetCurrentCGDisplay(_:_:)`](cvdisplaylinksetcurrentcgdisplay(____)~8a2993.md) — Sets the current display of a display link. *(deprecated)*
- [`CVDisplayLinkSetCurrentCGDisplayFromOpenGLContext(_:_:_:)`](cvdisplaylinksetcurrentcgdisplayfromopenglcontext(______)~300ce4.md) — Selects the display link most optimal for the current renderer of an OpenGL context. *(deprecated)*
- [`CVDisplayLinkSetOutputCallback(_:_:_:)`](cvdisplaylinksetoutputcallback(______)~932530.md) — Sets the renderer output callback function. *(deprecated)*
- [`CVDisplayLinkSetOutputHandler(_:_:)`](cvdisplaylinksetoutputhandler(____)~78a64d.md) *(deprecated)*
- [`CVDisplayLinkOutputHandler`](cvdisplaylinkoutputhandler.md)

### Inspecting Display Links

- [`CVDisplayLinkGetCurrentCGDisplay(_:)`](cvdisplaylinkgetcurrentcgdisplay(__)~2ddb0c.md) — Gets the current display associated with a display link. *(deprecated)*
- [`CVDisplayLinkGetCurrentTime(_:_:)`](cvdisplaylinkgetcurrenttime(____)~126d49.md) — Retrieves the current (“now”) time of a given display link. *(deprecated)*
- [`CVDisplayLinkTranslateTime(_:_:_:)`](cvdisplaylinktranslatetime(______)~922f69.md) — Translates the time in the display link’s time base from one representation to another. *(deprecated)*
- [`CVDisplayLinkGetActualOutputVideoRefreshPeriod(_:)`](cvdisplaylinkgetactualoutputvideorefreshperiod(__)~88b511.md) — Retrieves the actual output refresh period of a display as measured by the system time. *(deprecated)*
- [`CVDisplayLinkGetNominalOutputVideoRefreshPeriod(_:)`](cvdisplaylinkgetnominaloutputvideorefreshperiod(__)~916219.md) — Retrieves the nominal refresh period of a display link. *(deprecated)*
- [`CVDisplayLinkGetOutputVideoLatency(_:)`](cvdisplaylinkgetoutputvideolatency(__)~d333ff.md) — Retrieves the nominal latency of a display link. *(deprecated)*
- [`CVDisplayLinkIsRunning(_:)`](cvdisplaylinkisrunning(__)~6dbcf8.md) — Indicates whether a given display link is running. *(deprecated)*
- [`CVDisplayLinkGetTypeID()`](cvdisplaylinkgettypeid().md) — Obtains the Core Foundation ID for the display link data type. *(deprecated)*

### Managing Display Links

- [`CVDisplayLinkStart(_:)`](cvdisplaylinkstart(__)~9cfee6.md) — Activates a display link. *(deprecated)*
- [`CVDisplayLinkStop(_:)`](cvdisplaylinkstop(__)~910478.md) — Stops a display link. *(deprecated)*

### Data Types

- [`CVDisplayLink`](cvdisplaylink.md) — A reference to a display link object.
- [`CVOptionFlags`](cvoptionflags.md) — The flags to be used for the display link output callback function.

### Callbacks

- [`CVDisplayLinkOutputCallback`](cvdisplaylinkoutputcallback.md) — A type for a display link callback function that the system invokes when it’s time for the app to output a video frame.
- [`CVDisplayLinkOutputHandler`](cvdisplaylinkoutputhandler.md)

## See Also

### Time Management

- [CVTime](cvtime-q1e.md) — A structure used for storing Core Video time values.
