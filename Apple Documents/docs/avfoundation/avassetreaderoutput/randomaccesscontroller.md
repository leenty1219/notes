---
title: "AVAssetReaderOutput.RandomAccessController"
path: /documentation/avfoundation/avassetreaderoutput/randomaccesscontroller
url: https://developer.apple.com/documentation/avfoundation/avassetreaderoutput/randomaccesscontroller
kind: class
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# AVAssetReaderOutput.RandomAccessController

*Class*

Object used to reset an output provider to read specified time ranges.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
class RandomAccessController
```

## Topics

### Configuring a controller

- [`markConfigurationAsFinal()`](randomaccesscontroller/markconfigurationasfinal().md) — Informs the provider that no more reconfiguration of time ranges is necessary and allows the attached AVAssetReader to advance to `AVAssetReaderStatus/completed`.
- [`resetForReading(timeRanges:)`](randomaccesscontroller/resetforreading(timeranges_)~ba3c1d.md) — Starts reading over with a new set of time ranges.

## See Also

### Copying sample buffers

- [`copyNextSampleBuffer()`](copynextsamplebuffer().md) — Copies the next sample buffer from the output. *(deprecated)*
- [`AVAssetReaderOutput.Provider`](provider.md) — An object that reads a collection of samples of a common media type from an asset reader.
- [`AVAssetReaderOutput.SupportedPayload`](supportedpayload.md)
