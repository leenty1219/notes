---
title: "append(_:with:)"
path: /documentation/avfoundation/avassetwriterinput/pixelbufferreceiver/append(_:with:)
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/pixelbufferreceiver/append(_:with:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# append(_:with:)

*Instance Method*

Suspends until the input is ready for more media data, then appends the pixel buffer.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
nonisolated(nonsending) func append(_ pixelBuffer: CVReadOnlyPixelBuffer, with presentationTime: CMTime) async throws
```

## Parameters

- `pixelBuffer`: The pixel buffer to be appended.
- `presentationTime`: The presentation time for the pixel buffer to be appended.

## Discussion

> **Throws**
>
> An error if the underlying writer failed.

## See Also

### Appending pixel buffers

- [`appendImmediately(_:with:)`](appendimmediately(__with_)~69b6db.md) — Appends the pixel buffer synchronously if the input is ready for more media data.
- [`finish()`](finish().md) — Indicates to the AVAssetWriter that no more buffers will be appended to this receiver.
