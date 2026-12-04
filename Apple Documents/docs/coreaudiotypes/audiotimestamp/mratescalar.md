---
title: "mRateScalar"
path: /documentation/coreaudiotypes/audiotimestamp/mratescalar
url: https://developer.apple.com/documentation/coreaudiotypes/audiotimestamp/mratescalar
kind: property
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# mRateScalar

*Instance Property*

The ratio of actual host ticks per sample frame to the nominal host ticks per sample frame.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
var mRateScalar: Float64
```

## See Also

### Accessing the Data

- [`mFlags`](mflags.md) — A set of flags indicating which representations of the time are valid; see `Audio Time Stamp Flags` and `Audio Time Stamp Flag Combination Constant`.
- [`mHostTime`](mhosttime.md) — The host machine’s time base (see `CoreAudio/HostTime.h`).
- [`mReserved`](mreserved.md) — Pads the structure out to force an even 8-byte alignment.
- [`mSMPTETime`](msmptetime.md) — The SMPTE time (see [`SMPTETime`](../smptetime.md)).
- [`mSampleTime`](msampletime.md) — The absolute sample frame time.
- [`mWordClockTime`](mwordclocktime.md) — The word clock time.
