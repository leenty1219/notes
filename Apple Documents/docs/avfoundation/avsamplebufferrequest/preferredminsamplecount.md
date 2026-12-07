---
title: "preferredMinSampleCount"
path: /documentation/avfoundation/avsamplebufferrequest/preferredminsamplecount
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferrequest/preferredminsamplecount
kind: property
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.10+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# preferredMinSampleCount

*Instance Property*

The preferred minimum number of samples to load.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.10+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var preferredMinSampleCount: Int { get set }
```

## Discussion

A value that isn’t `0` indicates the preferred number of samples to load. Fewer samples may be loaded if there is a change of format description.

## See Also

### Configuring sample buffer request parameters

- [`direction`](direction-swift.property.md) — The buffer sample direction.
- [`AVSampleBufferRequest.Direction`](direction-swift.enum.md) — The modes that describe the buffer request direction.
- [`limitCursor`](limitcursor.md) — The limiting position for sample loading.
- [`maxSampleCount`](maxsamplecount.md) — The maximum number of samples to load.
- [`mode`](mode-swift.property.md) — The sample buffer request mode.
- [`AVSampleBufferRequest.Mode`](mode-swift.enum.md) — The modes in which a sample buffer generator processes a request.
- [`overrideTime`](overridetime.md) — The deadline for sample data and output PTS for the sample buffer.
- [`startCursor`](startcursor.md) — The starting cursor position.
