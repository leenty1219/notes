---
title: "AVSampleBufferRequest.Mode.opportunistic"
path: /documentation/avfoundation/avsamplebufferrequest/mode-swift.enum/opportunistic
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferrequest/mode-swift.enum/opportunistic
kind: case
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVSampleBufferRequest.Mode.opportunistic

*Case*

A mode that indicates that opportunistic sample buffer creation requests load data as soon as possible.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case opportunistic
```

## Discussion

In situations with multiple competing requests, a sample buffer generator may defer an opportunistic request in favor of another immediate request, or a scheduled requests with a presentation time close to the timebase time.

> **Important**
>
>  The system may postpone an opportunistic request indefinitely. Don’t use this mode for time-sensitive processing.

## See Also

### Mode scheduling

- [`AVSampleBufferRequest.Mode.immediate`](immediate.md) — A mode that indicates that sample buffer creation requests load data as soon as possible.
- [`AVSampleBufferRequest.Mode.scheduled`](scheduled.md) — A mode that indicates that sample buffer creation requests load data according to a scheduled deadline.
