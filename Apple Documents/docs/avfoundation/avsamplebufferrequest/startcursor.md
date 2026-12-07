---
title: "startCursor"
path: /documentation/avfoundation/avsamplebufferrequest/startcursor
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferrequest/startcursor
kind: property
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.10+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# startCursor

*Instance Property*

The starting cursor position.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.10+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var startCursor: AVSampleCursor { get }
```

## Discussion

The [`CMSampleBuffer`](../../coremedia/cmsamplebuffer.md) created with the request must include the sample at this position.

## See Also

### Configuring sample buffer request parameters

- [`direction`](direction-swift.property.md) — The buffer sample direction.
- [`AVSampleBufferRequest.Direction`](direction-swift.enum.md) — The modes that describe the buffer request direction.
- [`limitCursor`](limitcursor.md) — The limiting position for sample loading.
- [`maxSampleCount`](maxsamplecount.md) — The maximum number of samples to load.
- [`mode`](mode-swift.property.md) — The sample buffer request mode.
- [`AVSampleBufferRequest.Mode`](mode-swift.enum.md) — The modes in which a sample buffer generator processes a request.
- [`overrideTime`](overridetime.md) — The deadline for sample data and output PTS for the sample buffer.
- [`preferredMinSampleCount`](preferredminsamplecount.md) — The preferred minimum number of samples to load.
