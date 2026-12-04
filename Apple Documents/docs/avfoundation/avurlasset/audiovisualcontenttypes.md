---
title: "audiovisualContentTypes"
path: /documentation/avfoundation/avurlasset/audiovisualcontenttypes
url: https://developer.apple.com/documentation/avfoundation/avurlasset/audiovisualcontenttypes
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# audiovisualContentTypes

*Type Property*

Provides the content types the AVURLAsset class understands.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
class var audiovisualContentTypes: [UTType] { get }
```

## Return Value

An NSArray of UTTypes identifying the content types the AVURLAsset class understands.

## See Also

### Determining supported media types

- [`audiovisualTypes()`](audiovisualtypes().md) — Returns an array of the file types the asset supports. *(deprecated)*
- [`audiovisualMIMETypes()`](audiovisualmimetypes().md) — Returns an array of the MIME types the asset supports.
- [`isPlayableExtendedMIMEType(_:)`](isplayableextendedmimetype(__)~a83c69.md) — Returns a Boolean value that indicates whether the asset is playable with the specified codecs and container type.
