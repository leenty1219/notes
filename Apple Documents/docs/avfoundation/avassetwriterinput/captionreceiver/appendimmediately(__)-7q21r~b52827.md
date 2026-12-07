---
title: "appendImmediately(_:)"
path: /documentation/avfoundation/avassetwriterinput/captionreceiver/appendimmediately(_:)-7q21r
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/captionreceiver/appendimmediately(_:)-7q21r
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+"
---

# appendImmediately(_:)

*Instance Method*

Appends the caption group synchronously if the input is ready for more media data.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+

```swift
func appendImmediately(_ captionGroup: AVCaptionGroup) throws -> Bool
```

## Parameters

- `captionGroup`: The caption group to be appended.

## Return Value

Returns true if the append was successful, false if the input was not ready for more media data.

## Discussion

> **Throws**
>
> An error if the underlying writer failed.

## See Also

### Appending captions

- [`append(_:)`](append(__)-4opbd~fd57b8.md) — Suspends until the input is ready for more media data, then appends the caption group.
- [`append(_:)`](append(__)-4wpi2~7bd23e.md) — Suspends until the input is ready for more media data, then appends the caption.
- [`appendImmediately(_:)`](appendimmediately(__)-9uy14~d5ed59.md) — Appends the caption synchronously if the input is ready for more media data.
- [`finish()`](finish().md) — Indicates to the AVAssetWriter that no more buffers will be appended to this receiver.
