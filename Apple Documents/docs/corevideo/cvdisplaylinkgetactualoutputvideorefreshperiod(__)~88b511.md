---
title: "CVDisplayLinkGetActualOutputVideoRefreshPeriod(_:)"
path: /documentation/corevideo/cvdisplaylinkgetactualoutputvideorefreshperiod(_:)
url: https://developer.apple.com/documentation/corevideo/cvdisplaylinkgetactualoutputvideorefreshperiod(_:)
kind: func
module: Core Video
platforms: "Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)"
---

# CVDisplayLinkGetActualOutputVideoRefreshPeriod(_:)

*Function*

Retrieves the actual output refresh period of a display as measured by the system time.

**Availability:** Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)

```swift
func CVDisplayLinkGetActualOutputVideoRefreshPeriod(_ displayLink: CVDisplayLink) -> Double
```

## Parameters

- `displayLink`: The display link to get the refresh period from.

## Return Value

A double-precision floating-point value representing the actual refresh period in seconds. This value may be zero if the device is not running or is otherwise unavailable.

## Discussion

This call returns the actual output refresh period computed relative to the system time (as measured using the [`CVGetCurrentHostTime()`](cvgetcurrenthosttime().md) function).

## See Also

### Inspecting Display Links

- [`CVDisplayLinkGetCurrentCGDisplay(_:)`](cvdisplaylinkgetcurrentcgdisplay(__)~2ddb0c.md) — Gets the current display associated with a display link. *(deprecated)*
- [`CVDisplayLinkGetCurrentTime(_:_:)`](cvdisplaylinkgetcurrenttime(____)~126d49.md) — Retrieves the current (“now”) time of a given display link. *(deprecated)*
- [`CVDisplayLinkTranslateTime(_:_:_:)`](cvdisplaylinktranslatetime(______)~922f69.md) — Translates the time in the display link’s time base from one representation to another. *(deprecated)*
- [`CVDisplayLinkGetNominalOutputVideoRefreshPeriod(_:)`](cvdisplaylinkgetnominaloutputvideorefreshperiod(__)~916219.md) — Retrieves the nominal refresh period of a display link. *(deprecated)*
- [`CVDisplayLinkGetOutputVideoLatency(_:)`](cvdisplaylinkgetoutputvideolatency(__)~d333ff.md) — Retrieves the nominal latency of a display link. *(deprecated)*
- [`CVDisplayLinkIsRunning(_:)`](cvdisplaylinkisrunning(__)~6dbcf8.md) — Indicates whether a given display link is running. *(deprecated)*
- [`CVDisplayLinkGetTypeID()`](cvdisplaylinkgettypeid().md) — Obtains the Core Foundation ID for the display link data type. *(deprecated)*
