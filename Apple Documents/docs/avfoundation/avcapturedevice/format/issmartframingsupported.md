---
title: "isSmartFramingSupported"
path: /documentation/avfoundation/avcapturedevice/format/issmartframingsupported
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/issmartframingsupported
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# isSmartFramingSupported

*Instance Property*

Returns `true` if smart framing is supported by the current format.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
var isSmartFramingSupported: Bool { get }
```

## Discussion

An ultra wide camera device that supports dynamic aspect ratio configuration may also support “smart framing monitoring” on particular formats.
