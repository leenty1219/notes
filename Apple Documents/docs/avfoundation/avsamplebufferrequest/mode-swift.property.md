---
title: "mode"
path: /documentation/avfoundation/avsamplebufferrequest/mode-swift.property
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferrequest/mode-swift.property
kind: property
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.10+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# mode

*Instance Property*

The sample buffer request mode.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.10+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var mode: AVSampleBufferRequest.Mode { get set }
```

## Discussion

Default is [`AVSampleBufferRequest.Mode.immediate`](mode-swift.enum/immediate.md).

## See Also

### Configuring sample buffer request parameters

- [`direction`](direction-swift.property.md) — The buffer sample direction.
- [`AVSampleBufferRequest.Direction`](direction-swift.enum.md) — The modes that describe the buffer request direction.
- [`limitCursor`](limitcursor.md) — The limiting position for sample loading.
- [`maxSampleCount`](maxsamplecount.md) — The maximum number of samples to load.
- [`AVSampleBufferRequest.Mode`](mode-swift.enum.md) — The modes in which a sample buffer generator processes a request.
- [`overrideTime`](overridetime.md) — The deadline for sample data and output PTS for the sample buffer.
- [`preferredMinSampleCount`](preferredminsamplecount.md) — The preferred minimum number of samples to load.
- [`startCursor`](startcursor.md) — The starting cursor position.
