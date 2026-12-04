---
title: "renditionSpecificAttributes(for:)"
path: /documentation/avfoundation/avassetvariant/audioattributes-swift.class/renditionspecificattributes(for:)
url: https://developer.apple.com/documentation/avfoundation/avassetvariant/audioattributes-swift.class/renditionspecificattributes(for:)
kind: method
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# renditionSpecificAttributes(for:)

*Instance Method*

Returns specific attributes for the media option.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func renditionSpecificAttributes(for mediaSelectionOption: AVMediaSelectionOption) -> AVAssetVariant.AudioAttributes.RenditionSpecificAttributes?
```

## Parameters

- `mediaSelectionOption`: The media option for which to retrieve attributes.

## Return Value

Attributes for the rendition, or `nil` of none exist.

## See Also

### Inspecting audio attributes

- [`formatIDs`](formatids.md) — The audio formats of the renditions present in the variant.
- [`AVAssetVariant.AudioAttributes.RenditionSpecificAttributes`](renditionspecificattributes.md) — An object that represents attributes specific to a particular rendition.
