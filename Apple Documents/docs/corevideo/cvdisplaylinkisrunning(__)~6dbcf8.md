---
title: "CVDisplayLinkIsRunning(_:)"
path: /documentation/corevideo/cvdisplaylinkisrunning(_:)
url: https://developer.apple.com/documentation/corevideo/cvdisplaylinkisrunning(_:)
kind: func
module: Core Video
platforms: "Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)"
---

# CVDisplayLinkIsRunning(_:)

*Function*

Indicates whether a given display link is running.

**Availability:** Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)

```swift
func CVDisplayLinkIsRunning(_ displayLink: CVDisplayLink) -> Bool
```

## Parameters

- `displayLink`: The display link whose run state you want to determine.

## Return Value

Returns `true` if the display link is running, `false` otherwise.

## See Also

### Inspecting Display Links

- [`CVDisplayLinkGetCurrentCGDisplay(_:)`](cvdisplaylinkgetcurrentcgdisplay(__)~2ddb0c.md) — Gets the current display associated with a display link. *(deprecated)*
- [`CVDisplayLinkGetCurrentTime(_:_:)`](cvdisplaylinkgetcurrenttime(____)~126d49.md) — Retrieves the current (“now”) time of a given display link. *(deprecated)*
- [`CVDisplayLinkTranslateTime(_:_:_:)`](cvdisplaylinktranslatetime(______)~922f69.md) — Translates the time in the display link’s time base from one representation to another. *(deprecated)*
- [`CVDisplayLinkGetActualOutputVideoRefreshPeriod(_:)`](cvdisplaylinkgetactualoutputvideorefreshperiod(__)~88b511.md) — Retrieves the actual output refresh period of a display as measured by the system time. *(deprecated)*
- [`CVDisplayLinkGetNominalOutputVideoRefreshPeriod(_:)`](cvdisplaylinkgetnominaloutputvideorefreshperiod(__)~916219.md) — Retrieves the nominal refresh period of a display link. *(deprecated)*
- [`CVDisplayLinkGetOutputVideoLatency(_:)`](cvdisplaylinkgetoutputvideolatency(__)~d333ff.md) — Retrieves the nominal latency of a display link. *(deprecated)*
- [`CVDisplayLinkGetTypeID()`](cvdisplaylinkgettypeid().md) — Obtains the Core Foundation ID for the display link data type. *(deprecated)*
