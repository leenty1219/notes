---
title: "rate"
path: /documentation/avfoundation/avdelegatingplaybackcoordinatorplaycommand/rate
url: https://developer.apple.com/documentation/avfoundation/avdelegatingplaybackcoordinatorplaycommand/rate
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# rate

*Instance Property*

A rate to use when starting playback.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
var rate: Float { get }
```

## Discussion

This value is always nonzero.

## See Also

### Accessing command details

- [`itemTime`](itemtime.md) — A time in the item timeline to use to begin playback.
- [`hostClockTime`](hostclocktime.md) — A host clock time to use to begin playback.
