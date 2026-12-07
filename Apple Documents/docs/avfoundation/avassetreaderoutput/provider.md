---
title: "AVAssetReaderOutput.Provider"
path: /documentation/avfoundation/avassetreaderoutput/provider
url: https://developer.apple.com/documentation/avfoundation/avassetreaderoutput/provider
kind: class
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# AVAssetReaderOutput.Provider

*Class*

An object that reads a collection of samples of a common media type from an asset reader.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
class Provider<Payload> where Payload : AVAssetReaderOutput.SupportedPayload
```

## Topics

### Reading media data

- [`captionsNotPresentInPreviousGroups(in:)`](provider/captionsnotpresentinpreviousgroups(in_)~928b31.md) — Returns the set of captions that are present in the given group but were not present in any group previously vended by calls to next().
- [`next()`](provider/next().md) — Returns the next piece of media data.

## See Also

### Copying sample buffers

- [`copyNextSampleBuffer()`](copynextsamplebuffer().md) — Copies the next sample buffer from the output. *(deprecated)*
- [`AVAssetReaderOutput.RandomAccessController`](randomaccesscontroller.md) — Object used to reset an output provider to read specified time ranges.
- [`AVAssetReaderOutput.SupportedPayload`](supportedpayload.md)
