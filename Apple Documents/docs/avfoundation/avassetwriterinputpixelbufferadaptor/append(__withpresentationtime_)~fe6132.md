---
title: "append(_:withPresentationTime:)"
path: /documentation/avfoundation/avassetwriterinputpixelbufferadaptor/append(_:withpresentationtime:)
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinputpixelbufferadaptor/append(_:withpresentationtime:)
kind: method
module: AVFoundation
platforms: "iOS 4.1+ (deprecated 27.0), iPadOS 4.1+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.7+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# append(_:withPresentationTime:)

*Instance Method*

Appends a pixel buffer to the adaptor.

**Availability:** iOS 4.1+ (deprecated 27.0), iPadOS 4.1+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.7+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
func append(_ pixelBuffer: CVPixelBuffer, withPresentationTime presentationTime: CMTime) -> Bool
```

## Parameters

- `pixelBuffer`: The pixel buffer to append.
- `presentationTime`: The pixel buffer’s presentation time. The time you specify is relative to the time you called [`startSession(atSourceTime:)`](../avassetwriter/startsession(atsourcetime_)~671ab2.md) with.

## Return Value

[`true`](../../swift/true.md) if the adaptor appends the pixel buffer; otherwise, [`false`](../../swift/false.md).
