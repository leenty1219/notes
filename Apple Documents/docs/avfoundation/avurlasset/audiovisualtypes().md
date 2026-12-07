---
title: "audiovisualTypes()"
path: /documentation/avfoundation/avurlasset/audiovisualtypes()
url: https://developer.apple.com/documentation/avfoundation/avurlasset/audiovisualtypes()
kind: method
module: AVFoundation
platforms: "iOS 5.0+ (deprecated 27.0), iPadOS 5.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.7+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 1.0+ (deprecated 27.0)"
---

# audiovisualTypes()

*Type Method*

Returns an array of the file types the asset supports.

**Availability:** iOS 5.0+ (deprecated 27.0), iPadOS 5.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.7+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 1.0+ (deprecated 27.0)

```swift
class func audiovisualTypes() -> [AVFileType]
```

## Return Value

An array of supported file types.

## See Also

### Determining supported media types

- [`audiovisualMIMETypes()`](audiovisualmimetypes().md) — Returns an array of the MIME types the asset supports.
- [`isPlayableExtendedMIMEType(_:)`](isplayableextendedmimetype(__)~a83c69.md) — Returns a Boolean value that indicates whether the asset is playable with the specified codecs and container type.
- [`audiovisualContentTypes`](audiovisualcontenttypes.md) — Provides the content types the AVURLAsset class understands.
