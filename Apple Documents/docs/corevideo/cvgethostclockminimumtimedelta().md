---
title: "CVGetHostClockMinimumTimeDelta()"
path: /documentation/corevideo/cvgethostclockminimumtimedelta()
url: https://developer.apple.com/documentation/corevideo/cvgethostclockminimumtimedelta()
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+"
---

# CVGetHostClockMinimumTimeDelta()

*Function*

Returns the smallest possible increment in the system time.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+

```swift
func CVGetHostClockMinimumTimeDelta() -> UInt32
```

## Return Value

The smallest valid increment in the system time.

## See Also

### Inspecting the Host Clock

- [`CVGetCurrentHostTime()`](cvgetcurrenthosttime().md) — Returns the current system time.
- [`CVGetHostClockFrequency()`](cvgethostclockfrequency().md) — Returns the frequency of updates to the system time.
