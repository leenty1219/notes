---
title: "CVDisplayLinkTranslateTime(_:_:_:)"
path: /documentation/corevideo/cvdisplaylinktranslatetime(_:_:_:)
url: https://developer.apple.com/documentation/corevideo/cvdisplaylinktranslatetime(_:_:_:)
kind: func
module: Core Video
platforms: "Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)"
---

# CVDisplayLinkTranslateTime(_:_:_:)

*Function*

Translates the time in the display link’s time base from one representation to another.

**Availability:** Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.4+ (deprecated 15.0)

```swift
func CVDisplayLinkTranslateTime(_ displayLink: CVDisplayLink, _ inTime: UnsafePointer<CVTimeStamp>, _ outTime: UnsafeMutablePointer<CVTimeStamp>) -> CVReturn
```

## Parameters

- `displayLink`: The display link whose time base should be used to do the translation.
- `inTime`: A pointer to a `CVTimeStamp` structure containing the source time to translate.
- `outTime`: A pointer to a `CVTimeStamp` structure into which the target time is written. Before calling, you must set the version field (currently `0`) to indicate which version of the structure you want. You should also set the `flags` field to specify which representations to translate to.

## Return Value

A Core Video result code. See [Core Video Constants](core-video-constants.md) for possible values.

## Discussion

Note that the display link has to be running for this call to succeed.

## See Also

### Inspecting Display Links

- [`CVDisplayLinkGetCurrentCGDisplay(_:)`](cvdisplaylinkgetcurrentcgdisplay(__)~2ddb0c.md) — Gets the current display associated with a display link. *(deprecated)*
- [`CVDisplayLinkGetCurrentTime(_:_:)`](cvdisplaylinkgetcurrenttime(____)~126d49.md) — Retrieves the current (“now”) time of a given display link. *(deprecated)*
- [`CVDisplayLinkGetActualOutputVideoRefreshPeriod(_:)`](cvdisplaylinkgetactualoutputvideorefreshperiod(__)~88b511.md) — Retrieves the actual output refresh period of a display as measured by the system time. *(deprecated)*
- [`CVDisplayLinkGetNominalOutputVideoRefreshPeriod(_:)`](cvdisplaylinkgetnominaloutputvideorefreshperiod(__)~916219.md) — Retrieves the nominal refresh period of a display link. *(deprecated)*
- [`CVDisplayLinkGetOutputVideoLatency(_:)`](cvdisplaylinkgetoutputvideolatency(__)~d333ff.md) — Retrieves the nominal latency of a display link. *(deprecated)*
- [`CVDisplayLinkIsRunning(_:)`](cvdisplaylinkisrunning(__)~6dbcf8.md) — Indicates whether a given display link is running. *(deprecated)*
- [`CVDisplayLinkGetTypeID()`](cvdisplaylinkgettypeid().md) — Obtains the Core Foundation ID for the display link data type. *(deprecated)*
