---
title: "AVAssetReaderOutput.SupportedPayload"
path: /documentation/avfoundation/avassetreaderoutput/supportedpayload
url: https://developer.apple.com/documentation/avfoundation/avassetreaderoutput/supportedpayload
kind: protocol
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# AVAssetReaderOutput.SupportedPayload

*Protocol*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
protocol SupportedPayload
```

## Relationships

### Conforming Types

- [`AVCaptionGroup`](../avcaptiongroup.md) — An object that represents zero or more captions that intersect in time.
- [`AVMutableTimedMetadataGroup`](../avmutabletimedmetadatagroup.md) — A mutable collection of metadata items that are valid for use during a specific time range.
- [`AVTimedMetadataGroup`](../avtimedmetadatagroup.md) — A collection of metadata items that are valid for use during a specific time range.

## See Also

### Copying sample buffers

- [`copyNextSampleBuffer()`](copynextsamplebuffer().md) — Copies the next sample buffer from the output. *(deprecated)*
- [`AVAssetReaderOutput.Provider`](provider.md) — An object that reads a collection of samples of a common media type from an asset reader.
- [`AVAssetReaderOutput.RandomAccessController`](randomaccesscontroller.md) — Object used to reset an output provider to read specified time ranges.
