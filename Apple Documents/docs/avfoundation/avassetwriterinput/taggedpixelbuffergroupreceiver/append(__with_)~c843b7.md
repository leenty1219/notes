---
title: "append(_:with:)"
path: /documentation/avfoundation/avassetwriterinput/taggedpixelbuffergroupreceiver/append(_:with:)
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/taggedpixelbuffergroupreceiver/append(_:with:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# append(_:with:)

*Instance Method*

Suspends until the input is ready for more media data, then appends the tagged pixel buffers.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
nonisolated(nonsending) func append(_ taggedPixelBufferGroup: [CMTaggedDynamicBuffer], with presentationTime: CMTime) async throws
```

## Parameters

- `taggedPixelBufferGroup`: The tagged pixel buffers to be appended.
- `presentationTime`: The presentation time for the tagged pixel buffers to be appended.

## Discussion

> **Throws**
>
> An error if the underlying writer failed.

## See Also

### Appending tagged buffers

- [`appendImmediately(_:with:)`](appendimmediately(__with_)~69b6db.md) — Appends the tagged pixel buffers synchronously if the input is ready for more media data.
- [`finish()`](finish().md) — Indicates to the AVAssetWriter that no more buffers will be appended to this receiver.
