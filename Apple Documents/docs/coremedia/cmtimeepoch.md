---
title: "CMTimeEpoch"
path: /documentation/coremedia/cmtimeepoch
url: https://developer.apple.com/documentation/coremedia/cmtimeepoch
kind: typealias
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeEpoch

*Type Alias*

An epoch for a time.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias CMTimeEpoch = Int64
```

## Discussion

The epoch is typically `0`, but you can use a different value — for example to denote a particular iteration of a loop.

## See Also

### Data Types

- [`CMTime`](cmtime.md) — A structure that represents time.
- [`CMTimeValue`](cmtimevalue.md) — An integer time value.
- [`CMTimeScale`](cmtimescale.md) — An integer timescale.
- [`CMTimeFlags`](cmtimeflags.md) — A structure that defines the flags for a time value.
