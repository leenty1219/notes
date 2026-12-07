---
title: "append(_:)"
path: /documentation/avfoundation/avassetwriterinput/metadatareceiver/append(_:)
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/metadatareceiver/append(_:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# append(_:)

*Instance Method*

Suspends until the input is ready for more media data, then appends the timed metadata group.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
nonisolated(nonsending) func append(_ timedMetadataGroup: AVTimedMetadataGroup) async throws
```

## Parameters

- `timedMetadataGroup`: The timed metadata group to be appended.

## Discussion

> **Throws**
>
> An error if the underlying writer failed.

## See Also

### Appending metadata

- [`appendImmediately(_:)`](appendimmediately(__)~73b704.md) — Appends the timed metadata group synchronously if the input is ready for more media data.
- [`finish()`](finish().md) — Indicates to the AVAssetWriter that no more buffers will be appended to this receiver.
