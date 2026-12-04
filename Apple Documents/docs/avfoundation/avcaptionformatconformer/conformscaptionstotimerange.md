---
title: "conformsCaptionsToTimeRange"
path: /documentation/avfoundation/avcaptionformatconformer/conformscaptionstotimerange
url: https://developer.apple.com/documentation/avfoundation/avcaptionformatconformer/conformscaptionstotimerange
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# conformsCaptionsToTimeRange

*Instance Property*

A Boolean value that indicates whether to conform the time range of a canonical caption.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
var conformsCaptionsToTimeRange: Bool { get set }
```

## Discussion

By default, this property value is [`false`](../../swift/false.md). If you set the value to [`true`](../../swift/true.md), this object conforms the time range of captions to fit its encoded data.

When this object conforms captions to CAE608 format, it encodes them so that each CAE608 2-byte control code fits into one frame duration (1001/30000).

## See Also

### Conforming captions

- [`conformedCaption(for:)`](conformedcaption(for_)~ea2f6c.md) — Creates a caption that conforms to a specific format.
