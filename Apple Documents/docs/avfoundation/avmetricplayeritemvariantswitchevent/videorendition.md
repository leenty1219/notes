---
title: "videoRendition"
path: /documentation/avfoundation/avmetricplayeritemvariantswitchevent/videorendition
url: https://developer.apple.com/documentation/avfoundation/avmetricplayeritemvariantswitchevent/videorendition
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# videoRendition

*Instance Property*

Represents the currently selected video rendition’s identifiers.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var videoRendition: AVMetricMediaRendition { get }
```

## Discussion

Subclasses of this type that are used from Swift must fulfill the requirements of a Sendable type.

## See Also

### Inspecting the event

- [`didSucceed`](didsucceed.md)
- [`fromVariant`](fromvariant.md)
- [`loadedTimeRanges`](loadedtimeranges-5lkmg.md)
- [`toVariant`](tovariant.md)
- [`audioRendition`](audiorendition.md) — Represents the currently selected video rendition’s identifiers.
- [`subtitleRendition`](subtitlerendition.md) — Represents the currently selected audio rendition’s identifiers.
