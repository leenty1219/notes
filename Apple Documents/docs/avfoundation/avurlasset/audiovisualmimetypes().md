---
title: "audiovisualMIMETypes()"
path: /documentation/avfoundation/avurlasset/audiovisualmimetypes()
url: https://developer.apple.com/documentation/avfoundation/avurlasset/audiovisualmimetypes()
kind: method
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# audiovisualMIMETypes()

*Type Method*

Returns an array of the MIME types the asset supports.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class func audiovisualMIMETypes() -> [String]
```

## Return Value

An array of MIME type strings.

## See Also

### Determining supported media types

- [`audiovisualTypes()`](audiovisualtypes().md) — Returns an array of the file types the asset supports. *(deprecated)*
- [`isPlayableExtendedMIMEType(_:)`](isplayableextendedmimetype(__)~a83c69.md) — Returns a Boolean value that indicates whether the asset is playable with the specified codecs and container type.
- [`audiovisualContentTypes`](audiovisualcontenttypes.md) — Provides the content types the AVURLAsset class understands.
