---
title: "unsupportedCaptureOutputClasses"
path: /documentation/avfoundation/avcapturedevice/format/unsupportedcaptureoutputclasses
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/unsupportedcaptureoutputclasses
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# unsupportedCaptureOutputClasses

*Instance Property*

The list of capture output subclasses not allowed for capture with this format, if any.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var unsupportedCaptureOutputClasses: [AnyClass] { get }
```

## Discussion

As a rule, capture formats with a given [`mediaType`](mediatype.md) are available for use with all [`AVCaptureOutput`](../../avcaptureoutput.md) subclasses that accept that media type. However, this isn’t always the case. For example, formats for high-resolution photo capture may not support the [`AVCaptureMovieFileOutput`](../../avcapturemoviefileoutput.md) class due to bandwidth limitations.
