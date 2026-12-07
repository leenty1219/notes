---
title: "AVSampleBufferRequest.Direction.reverse"
path: /documentation/avfoundation/avsamplebufferrequest/direction-swift.enum/reverse
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferrequest/direction-swift.enum/reverse
kind: case
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVSampleBufferRequest.Direction.reverse

*Case*

The number of previous samples may be zero or greater.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case reverse
```

## Discussion

The number of previous samples allowed is subject to the [`limitCursor`](../limitcursor.md), [`preferredMinSampleCount`](../preferredminsamplecount.md), and [`maxSampleCount`](../maxsamplecount.md) property values.

## See Also

### Buffer direction

- [`AVSampleBufferRequest.Direction.forward`](forward.md) — The number of following samples may be zero or greater.
- [`AVSampleBufferRequest.Direction.none`](none.md) — A single sample will be loaded.
