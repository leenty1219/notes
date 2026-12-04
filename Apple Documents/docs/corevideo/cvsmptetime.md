---
title: "CVSMPTETime"
path: /documentation/corevideo/cvsmptetime
url: https://developer.apple.com/documentation/corevideo/cvsmptetime
kind: struct
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CVSMPTETime

*Structure*

A structure for holding an SMPTE time.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
struct CVSMPTETime
```

## Topics

### Initializers

- [`init()`](cvsmptetime/init().md)
- [`init(subframes:subframeDivisor:counter:type:flags:hours:minutes:seconds:frames:)`](cvsmptetime/init(subframes_subframedivisor_counter_type_flags_hours_minutes_seconds_frames_)-4yakl~14849c.md)
- [`init(subframes:subframeDivisor:counter:type:flags:hours:minutes:seconds:frames:)`](cvsmptetime/init(subframes_subframedivisor_counter_type_flags_hours_minutes_seconds_frames_)-7s092~a5c685.md)

### Properties

- [`counter`](cvsmptetime/counter.md) — The total number of messages received.
- [`flags`](cvsmptetime/flags.md) — A set of flags that indicate the SMPTE state.
- [`frames`](cvsmptetime/frames.md) — The number of frames in the full message.
- [`hours`](cvsmptetime/hours.md) — The number of hours in the full message.
- [`minutes`](cvsmptetime/minutes.md) — The number of minutes in the full message.
- [`seconds`](cvsmptetime/seconds.md) — The number of seconds in the full message.
- [`subframeDivisor`](cvsmptetime/subframedivisor.md) — The number of subframes per frame (typically, 80).
- [`subframes`](cvsmptetime/subframes.md) — The number of subframes in the full message.
- [`type`](cvsmptetime/type.md) — The kind of SMPTE time type.

### Instance Properties

- [`flagOptions`](cvsmptetime/flagoptions.md) — `CVSMPTETimeFlags` representation of `CVSMPTETime.flags`
- [`typeOptions`](cvsmptetime/typeoptions.md) — `CVSMPTETimeType` representation of `CVSMPTETime.type`

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data Types

- [`CVTime`](cvtime.md) — A structure for reporting Core Video time values.
- [CVTimeStamp](cvtimestamp-api.md) — A structure for representing a display timestamp.
