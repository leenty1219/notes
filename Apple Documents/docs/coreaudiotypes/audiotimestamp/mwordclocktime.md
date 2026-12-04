---
title: "mWordClockTime"
path: /documentation/coreaudiotypes/audiotimestamp/mwordclocktime
url: https://developer.apple.com/documentation/coreaudiotypes/audiotimestamp/mwordclocktime
kind: property
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# mWordClockTime

*Instance Property*

The word clock time.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
var mWordClockTime: UInt64
```

## See Also

### Accessing the Data

- [`mFlags`](mflags.md) — A set of flags indicating which representations of the time are valid; see `Audio Time Stamp Flags` and `Audio Time Stamp Flag Combination Constant`.
- [`mHostTime`](mhosttime.md) — The host machine’s time base (see `CoreAudio/HostTime.h`).
- [`mRateScalar`](mratescalar.md) — The ratio of actual host ticks per sample frame to the nominal host ticks per sample frame.
- [`mReserved`](mreserved.md) — Pads the structure out to force an even 8-byte alignment.
- [`mSMPTETime`](msmptetime.md) — The SMPTE time (see [`SMPTETime`](../smptetime.md)).
- [`mSampleTime`](msampletime.md) — The absolute sample frame time.
