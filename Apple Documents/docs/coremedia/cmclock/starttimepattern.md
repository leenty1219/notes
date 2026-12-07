---
title: "CMClock.StartTimePattern"
path: /documentation/coremedia/cmclock/starttimepattern
url: https://developer.apple.com/documentation/coremedia/cmclock/starttimepattern
kind: struct
module: Core Media
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CMClock.StartTimePattern

*Structure*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct StartTimePattern
```

## Topics

### Initializers

- [`init(clockStartTime:hostClockStartTime:deltaBetweenPreferredStartTimes:)`](starttimepattern/init(clockstarttime_hostclockstarttime_deltabetweenpreferredstarttimes_)~73c0b1.md)

### Instance Properties

- [`clockStartTime`](starttimepattern/clockstarttime.md) — The clock time of the next preferred start time.
- [`deltaBetweenPreferredStartTimes`](starttimepattern/deltabetweenpreferredstarttimes.md) — The delta between successive preferred start times.
- [`hostClockStartTime`](starttimepattern/hostclockstarttime.md) — The host clock time of the next preferred start time.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
