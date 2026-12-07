---
title: "appendImmediately(_:with:)"
path: /documentation/avfoundation/avassetwriterinput/taggedpixelbuffergroupreceiver/appendimmediately(_:with:)
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/taggedpixelbuffergroupreceiver/appendimmediately(_:with:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# appendImmediately(_:with:)

*Instance Method*

Appends the tagged pixel buffers synchronously if the input is ready for more media data.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
func appendImmediately(_ taggedPixelBufferGroup: [CMTaggedDynamicBuffer], with presentationTime: CMTime) throws -> Bool
```

## Parameters

- `taggedPixelBufferGroup`: The tagged pixel buffers to be appended.
- `presentationTime`: The presentation time for the tagged pixel buffers to be appended.

## Return Value

Returns true if the append was successful, false if the input was not ready for more media data.

## Discussion

> **Throws**
>
> An error if the underlying writer failed.

## See Also

### Appending tagged buffers

- [`append(_:with:)`](append(__with_)~c843b7.md) — Suspends until the input is ready for more media data, then appends the tagged pixel buffers.
- [`finish()`](finish().md) — Indicates to the AVAssetWriter that no more buffers will be appended to this receiver.
