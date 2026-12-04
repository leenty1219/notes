---
title: "isPlayableExtendedMIMEType(_:)"
path: /documentation/avfoundation/avurlasset/isplayableextendedmimetype(_:)
url: https://developer.apple.com/documentation/avfoundation/avurlasset/isplayableextendedmimetype(_:)
kind: method
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# isPlayableExtendedMIMEType(_:)

*Type Method*

Returns a Boolean value that indicates whether the asset is playable with the specified codecs and container type.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class func isPlayableExtendedMIMEType(_ extendedMIMEType: String) -> Bool
```

## Parameters

- `extendedMIMEType`: An extended MIME type string such as `video/3gpp2; codecs=“mp4v.20.9, mp4a.E1”` or `audio/aac; codecs=“mp4a.E1”`.

## Return Value

[`true`](../../swift/true.md) if the asset is playable with the specified codec and container type; otherwise, [`false`](../../swift/false.md).

## See Also

### Determining supported media types

- [`audiovisualTypes()`](audiovisualtypes().md) — Returns an array of the file types the asset supports. *(deprecated)*
- [`audiovisualMIMETypes()`](audiovisualmimetypes().md) — Returns an array of the MIME types the asset supports.
- [`audiovisualContentTypes`](audiovisualcontenttypes.md) — Provides the content types the AVURLAsset class understands.
