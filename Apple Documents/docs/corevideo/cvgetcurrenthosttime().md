---
title: "CVGetCurrentHostTime()"
path: /documentation/corevideo/cvgetcurrenthosttime()
url: https://developer.apple.com/documentation/corevideo/cvgetcurrenthosttime()
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+"
---

# CVGetCurrentHostTime()

*Function*

Returns the current system time.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+

```swift
func CVGetCurrentHostTime() -> UInt64
```

## Return Value

The current host time.

## Discussion

In macOS, the host time bases for Core Video and CoreAudio are identical—both are based on the `mach_absolute_time` function—so the values returned from either API can be used interchangeably.

## See Also

### Inspecting the Host Clock

- [`CVGetHostClockFrequency()`](cvgethostclockfrequency().md) — Returns the frequency of updates to the system time.
- [`CVGetHostClockMinimumTimeDelta()`](cvgethostclockminimumtimedelta().md) — Returns the smallest possible increment in the system time.
