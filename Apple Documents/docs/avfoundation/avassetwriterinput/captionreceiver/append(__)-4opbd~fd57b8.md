---
title: "append(_:)"
path: /documentation/avfoundation/avassetwriterinput/captionreceiver/append(_:)-4opbd
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/captionreceiver/append(_:)-4opbd
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+"
---

# append(_:)

*Instance Method*

Suspends until the input is ready for more media data, then appends the caption group.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+

```swift
nonisolated(nonsending) func append(_ captionGroup: AVCaptionGroup) async throws
```

## Parameters

- `captionGroup`: The caption group to be appended.

## Discussion

> **Throws**
>
> An error if the underlying writer failed.

## See Also

### Appending captions

- [`append(_:)`](append(__)-4wpi2~7bd23e.md) — Suspends until the input is ready for more media data, then appends the caption.
- [`appendImmediately(_:)`](appendimmediately(__)-7q21r~b52827.md) — Appends the caption group synchronously if the input is ready for more media data.
- [`appendImmediately(_:)`](appendimmediately(__)-9uy14~d5ed59.md) — Appends the caption synchronously if the input is ready for more media data.
- [`finish()`](finish().md) — Indicates to the AVAssetWriter that no more buffers will be appended to this receiver.
