---
title: "videoAttributes"
path: /documentation/avfoundation/avassetvariant/videoattributes-swift.property
url: https://developer.apple.com/documentation/avfoundation/avassetvariant/videoattributes-swift.property
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# videoAttributes

*Instance Property*

The video rendition attributes for the variant.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var videoAttributes: AVAssetVariant.VideoAttributes? { get }
```

## Discussion

This property value is `nil` if the variant defines no video attributes.

## See Also

### Configuring attributes

- [`audioAttributes`](audioattributes-swift.property.md) — The audio rendition attributes for the variant.
- [`AVAssetVariant.AudioAttributes`](audioattributes-swift.class.md) — An object that defines the audio attributes for an asset variant.
- [`AVAssetVariant.VideoAttributes`](videoattributes-swift.class.md) — An object that defines the video attributes for an asset variant.
