---
title: "CVDisplayLinkGetOutputVideoLatency(_:)"
path: /documentation/corevideo/cvdisplaylinkgetoutputvideolatency(_:)
url: https://developer.apple.com/documentation/corevideo/cvdisplaylinkgetoutputvideolatency(_:)
kind: func
module: Core Video
platforms: "Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)"
---

# CVDisplayLinkGetOutputVideoLatency(_:)

*Function*

Retrieves the nominal latency of a display link.

**Availability:** Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)

```swift
func CVDisplayLinkGetOutputVideoLatency(_ displayLink: CVDisplayLink) -> CVTime
```

## Parameters

- `displayLink`: The display link whose latency value you want to obtain.

## Return Value

A `CVTime` structure that holds the latency value. This value may be indefinite.

## Discussion

This call allows you to retrieve the device’s built-in output latency. For example, an NTSC device with one frame of latency might report back 1001/30000 or 2002/60000.

## See Also

### Inspecting Display Links

- [`CVDisplayLinkGetCurrentCGDisplay(_:)`](cvdisplaylinkgetcurrentcgdisplay(__)~2ddb0c.md) — Gets the current display associated with a display link. *(deprecated)*
- [`CVDisplayLinkGetCurrentTime(_:_:)`](cvdisplaylinkgetcurrenttime(____)~126d49.md) — Retrieves the current (“now”) time of a given display link. *(deprecated)*
- [`CVDisplayLinkTranslateTime(_:_:_:)`](cvdisplaylinktranslatetime(______)~922f69.md) — Translates the time in the display link’s time base from one representation to another. *(deprecated)*
- [`CVDisplayLinkGetActualOutputVideoRefreshPeriod(_:)`](cvdisplaylinkgetactualoutputvideorefreshperiod(__)~88b511.md) — Retrieves the actual output refresh period of a display as measured by the system time. *(deprecated)*
- [`CVDisplayLinkGetNominalOutputVideoRefreshPeriod(_:)`](cvdisplaylinkgetnominaloutputvideorefreshperiod(__)~916219.md) — Retrieves the nominal refresh period of a display link. *(deprecated)*
- [`CVDisplayLinkIsRunning(_:)`](cvdisplaylinkisrunning(__)~6dbcf8.md) — Indicates whether a given display link is running. *(deprecated)*
- [`CVDisplayLinkGetTypeID()`](cvdisplaylinkgettypeid().md) — Obtains the Core Foundation ID for the display link data type. *(deprecated)*
