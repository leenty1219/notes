---
title: "version"
path: /documentation/corevideo/cvtimestamp/version
url: https://developer.apple.com/documentation/corevideo/cvtimestamp/version
kind: property
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# version

*Instance Property*

The current `CVTimeStamp` structure is version 0. Some functions require you to specify a version when passing in a timestamp structure to be filled.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
var version: UInt32
```

## See Also

### Properties

- [`flags`](flags.md) — A bit field containing additional information about the timestamp.
- [`hostTime`](hosttime.md) — The system time measured by the timestamp.
- [`rateScalar`](ratescalar.md) — The current rate of the device as measured by the timestamps, divided by the nominal rate.
- [`reserved`](reserved.md) — Reserved. Do not use.
- [`smpteTime`](smptetime.md) — The SMPTE time representation of the timestamp.
- [`videoRefreshPeriod`](videorefreshperiod.md)
- [`videoTime`](videotime.md) — The start of a frame (or field for interlaced video).
- [`videoTimeScale`](videotimescale.md) — The scale (in units per second) of the `videoTimeScale` and `videoRefreshPeriod` fields.
