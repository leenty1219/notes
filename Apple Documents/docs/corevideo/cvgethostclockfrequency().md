---
title: "CVGetHostClockFrequency()"
path: /documentation/corevideo/cvgethostclockfrequency()
url: https://developer.apple.com/documentation/corevideo/cvgethostclockfrequency()
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+"
---

# CVGetHostClockFrequency()

*Function*

Returns the frequency of updates to the system time.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+

```swift
func CVGetHostClockFrequency() -> Double
```

## Return Value

The current host frequency.

## Discussion

In macOS, the host time bases for Core Video and CoreAudio are identical—both are based on the `mach_absolute_time` function—so the values returned from either API can be used interchangeably.

## See Also

### Inspecting the Host Clock

- [`CVGetCurrentHostTime()`](cvgetcurrenthosttime().md) — Returns the current system time.
- [`CVGetHostClockMinimumTimeDelta()`](cvgethostclockminimumtimedelta().md) — Returns the smallest possible increment in the system time.
