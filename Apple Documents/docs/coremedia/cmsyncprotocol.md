---
title: "CMSyncProtocol"
path: /documentation/coremedia/cmsyncprotocol
url: https://developer.apple.com/documentation/coremedia/cmsyncprotocol
kind: protocol
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSyncProtocol

*Protocol*

A type that provides behavior for syncing time.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
protocol CMSyncProtocol : Sendable
```

## Topics

### Getting the Time

- [`time`](cmsyncprotocol/time.md) — The current time.

### Converting Time

- [`convertTime(_:to:)`](cmsyncprotocol/converttime(__to_)~e2f976.md) — Converts a time from one timebase or clock to another timebase or clock.

### Getting the Time Rate

- [`rate(relativeTo:)`](cmsyncprotocol/rate(relativeto_)~0c4262.md) — Queries the relative rate of one timebase or clock relative to another timebase or clock.
- [`rateAndAnchorTime(relativeTo:)`](cmsyncprotocol/rateandanchortime(relativeto_)~685189.md) — Queries the relative rate of one timebase or clock relative to another timebase or clock, and the times of each timebase or clock at which the relative rate went into effect.

### Determining Time Drift

- [`mightDrift(relativeTo:)`](cmsyncprotocol/mightdrift(relativeto_)~e5dd02.md) — Returns a Boolean value that indicates whether it’s possible for the clock to drift relative to the input.

## Relationships

### Inherits From

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`CMClock`](cmclock.md) — An object that represents a source of time.
- [`CMTimebase`](cmtimebase.md) — A model of a timeline under application control.

## See Also

### Data Types

- [`CMTimebase`](cmtimebase.md) — A model of a timeline under application control.
- [`CMSync`](cmsync.md) — A type that represents time syncing.
