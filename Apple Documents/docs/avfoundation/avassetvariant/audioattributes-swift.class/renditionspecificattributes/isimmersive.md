---
title: "isImmersive"
path: /documentation/avfoundation/avassetvariant/audioattributes-swift.class/renditionspecificattributes/isimmersive
url: https://developer.apple.com/documentation/avfoundation/avassetvariant/audioattributes-swift.class/renditionspecificattributes/isimmersive
kind: property
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# isImmersive

*Instance Property*

A Boolean value that indicates whether this variant contains virtualized or otherwise preprocessed audio content suitable for various purposes.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
var isImmersive: Bool { get }
```

## Discussion

If a variant audio redition is immersive it’s eligible for rendering to headphones or speakers.

## See Also

### Accessing attributes

- [`channelCount`](channelcount.md) — The count of audio channels in the rendition.
- [`isBinaural`](isbinaural.md) — A Boolean value that indicates the variant is best suited for delivery to headphones.
- [`isDownmix`](isdownmix.md) — A Boolean value that indicates whether the variant is a downmix derivative of other media of greater channel count.
