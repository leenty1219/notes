---
title: "exportPresets(compatibleWith:)"
path: /documentation/avfoundation/avassetexportsession/exportpresets(compatiblewith:)
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/exportpresets(compatiblewith:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0)"
---

# exportPresets(compatibleWith:)

*Type Method*

Returns compatible export presets for the asset.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0)

```swift
class func exportPresets(compatibleWith asset: AVAsset) -> [String]
```

## Parameters

- `asset`: An asset to export.

## Return Value

An array of compatible presets. See [Export presets](../export-presets.md) for preset values an asset export session supports.

## Discussion

Not all export presets are compatible with all assets. For example, video-only assets aren’t compatible with an audio-only preset. Call this method to determine the compatible presets for the asset you’re exporting.

> **Important**
>
>  Load the asset’s [`tracks`](../avasset/tracks.md) property before calling this method to avoid blocking the calling thread.
