---
title: "CVDisplayLinkGetNominalOutputVideoRefreshPeriod(_:)"
path: /documentation/corevideo/cvdisplaylinkgetnominaloutputvideorefreshperiod(_:)
url: https://developer.apple.com/documentation/corevideo/cvdisplaylinkgetnominaloutputvideorefreshperiod(_:)
kind: func
module: Core Video
platforms: "Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)"
---

# CVDisplayLinkGetNominalOutputVideoRefreshPeriod(_:)

*Function*

Retrieves the nominal refresh period of a display link.

**Availability:** Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)

```swift
func CVDisplayLinkGetNominalOutputVideoRefreshPeriod(_ displayLink: CVDisplayLink) -> CVTime
```

## Parameters

- `displayLink`: The display link whose refresh period you want to obtain.

## Return Value

A `CVTime` structure that holds the nominal refresh period. This value is indefinite if an invalid display link was specified.

## Discussion

This call allows one to retrieve the device’s ideal refresh period.   For example, an NTSC output device might report 1001/60000 to represent the exact NTSC vertical refresh rate.

## See Also

### Inspecting Display Links

- [`CVDisplayLinkGetCurrentCGDisplay(_:)`](cvdisplaylinkgetcurrentcgdisplay(__)~2ddb0c.md) — Gets the current display associated with a display link. *(deprecated)*
- [`CVDisplayLinkGetCurrentTime(_:_:)`](cvdisplaylinkgetcurrenttime(____)~126d49.md) — Retrieves the current (“now”) time of a given display link. *(deprecated)*
- [`CVDisplayLinkTranslateTime(_:_:_:)`](cvdisplaylinktranslatetime(______)~922f69.md) — Translates the time in the display link’s time base from one representation to another. *(deprecated)*
- [`CVDisplayLinkGetActualOutputVideoRefreshPeriod(_:)`](cvdisplaylinkgetactualoutputvideorefreshperiod(__)~88b511.md) — Retrieves the actual output refresh period of a display as measured by the system time. *(deprecated)*
- [`CVDisplayLinkGetOutputVideoLatency(_:)`](cvdisplaylinkgetoutputvideolatency(__)~d333ff.md) — Retrieves the nominal latency of a display link. *(deprecated)*
- [`CVDisplayLinkIsRunning(_:)`](cvdisplaylinkisrunning(__)~6dbcf8.md) — Indicates whether a given display link is running. *(deprecated)*
- [`CVDisplayLinkGetTypeID()`](cvdisplaylinkgettypeid().md) — Obtains the Core Foundation ID for the display link data type. *(deprecated)*
