---
title: "formatDescription"
path: /documentation/avfoundation/avcapturedevice/format/formatdescription
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/formatdescription
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+"
---

# formatDescription

*Instance Property*

An object describing the capture format.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+

```swift
var formatDescription: CMFormatDescription { get }
```

## Discussion

Calling this method doesn’t assume ownership of the returned [`CMFormatDescription`](../../../coremedia/cmformatdescription.md).

## See Also

### Determining supported media formats

- [`mediaType`](mediatype.md) — A constant describing the media type of an `AVCaptureDevice` active or supported format.
