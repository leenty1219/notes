---
title: "CVTime"
path: /documentation/corevideo/cvtime
url: https://developer.apple.com/documentation/corevideo/cvtime
kind: struct
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CVTime

*Structure*

A structure for reporting Core Video time values.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
struct CVTime
```

## Overview

This structure is equivalent to the QuickTime `QTTime` structure.

## Topics

### Initializers

- [`init()`](cvtime/init().md)
- [`init(timeValue:timeScale:flags:)`](cvtime/init(timevalue_timescale_flags_)~87b49f.md)
- [`init(timeValue:timeScale:)`](cvtime/init(timevalue_timescale_)~a1f8be.md) — Initialize a valid CVTime value. Note: When `timeValue` has nonzero value, `timeScale` must be greater than 0.

### Properties

- [`flags`](cvtime/flags.md) — The flags associated with the `CVTime` value. See [CVTime Values](cvtime-values.md) for possible values. If `kCVTimeIsIndefinite` is set, you should not use any of the other fields in this structure.
- [`timeScale`](cvtime/timescale.md) — The time scale for this value.
- [`timeValue`](cvtime/timevalue.md) — The time value.

### Instance Properties

- [`flagOptions`](cvtime/flagoptions.md) — `CVTimeFlags` representation of `CVTime.flags`

### Type Properties

- [`indefinite`](cvtime/indefinite.md) — CVTime with indefinite value
- [`zero`](cvtime/zero.md) — CVTime with 0 value

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data Types

- [CVTimeStamp](cvtimestamp-api.md) — A structure for representing a display timestamp.
- [`CVSMPTETime`](cvsmptetime.md) — A structure for holding an SMPTE time.
