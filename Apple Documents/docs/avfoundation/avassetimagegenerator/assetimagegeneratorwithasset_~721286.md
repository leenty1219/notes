---
title: "assetImageGeneratorWithAsset:"
path: /documentation/avfoundation/avassetimagegenerator/assetimagegeneratorwithasset:
url: https://developer.apple.com/documentation/avfoundation/avassetimagegenerator/assetimagegeneratorwithasset:
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# assetImageGeneratorWithAsset:

*Type Method*

Returns a new object that generates images for times within a video asset.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```occ
+ (instancetype) assetImageGeneratorWithAsset:(AVAsset *) asset;
```

## Parameters

- `asset`: A video asset from which to generate images.

## Return Value

A new image generator.

## See Also

### Creating an image generator

- [`init(asset:)`](init(asset_)~31277b.md) — Creates an object that generates images for times within a video asset.
