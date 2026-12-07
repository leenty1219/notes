---
title: "outputSettings"
path: /documentation/avfoundation/avassetwriterinput/outputsettings
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/outputsettings
kind: property
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# outputSettings

*Instance Property*

The settings to use for encoding media data you append to the output.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
var outputSettings: [String : Any]? { get }
```

## Discussion

A value of `nil` indicates that the input passes the samples through to the output without reencoding them.

## See Also

### Inspecting an input

- [`mediaType`](mediatype.md) — The media type of the samples that the input accepts.
- [`sourceFormatHint`](sourceformathint.md) — A hint about the format of the sample buffers to append to the input.
