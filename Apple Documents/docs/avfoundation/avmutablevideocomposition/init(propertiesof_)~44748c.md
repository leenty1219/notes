---
title: "init(propertiesOf:)"
path: /documentation/avfoundation/avmutablevideocomposition/init(propertiesof:)
url: https://developer.apple.com/documentation/avfoundation/avmutablevideocomposition/init(propertiesof:)
kind: init
module: AVFoundation
platforms: "iOS 6.0+ (deprecated 18.0), iPadOS 6.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.9+ (deprecated 15.0), tvOS 9.0+ (deprecated 18.0)"
---

# init(propertiesOf:)

*Initializer*

Creates a mutable video composition with the specified asset properties.

**Availability:** iOS 6.0+ (deprecated 18.0), iPadOS 6.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.9+ (deprecated 15.0), tvOS 9.0+ (deprecated 18.0)

```swift
init(propertiesOf asset: AVAsset)
```

## Parameters

- `asset`: An instance of [`AVAsset`](../avasset.md). Ensure that the duration and tracks properties of the asset are already loaded before invoking this method.

## Discussion

The returned `AVMutableVideoComposition` has instructions that respect the spatial properties and time ranges of the specified asset’s video tracks.

It also has the following values for its properties:

- A value for [`frameDuration`](frameduration.md) short enough to accommodate the greatest [`nominalFrameRate`](../avassettrack/nominalframerate.md) among the asset’s video tracks. If the [`nominalFrameRate`](../avassettrack/nominalframerate.md) of all of the asset’s video tracks is 0, a default frame rate of 30fps is used.
- If the specified asset is an instance of [`AVComposition`](../avcomposition.md), the [`renderSize`](rendersize.md) is set to the [`naturalSize`](../avcomposition/naturalsize.md) of the [`AVComposition`](../avcomposition.md); otherwise the [`renderSize`](rendersize.md) will be set to a value that encompasses all of the asset’s video tracks.
- A [`renderScale`](renderscale.md) of 1.0.
- The [`animationTool`](animationtool.md) property set to `nil`.

## See Also

### Creating a video composition

- [`videoComposition(withPropertiesOf:completionHandler:)`](videocomposition(withpropertiesof_completionhandler_)~4e6abc.md) — Returns a new video composition that’s configured to present the video tracks of the specified asset. *(deprecated)*
- [`videoComposition(withPropertiesOf:prototypeInstruction:completionHandler:)`](videocomposition(withpropertiesof_prototypeinstruction_completionhandler_)~f00f19.md) — Returns a new mutable video composition with the specified asset properties and a prototype video composition instruction. *(deprecated)*
- [`videoComposition(with:applyingCIFiltersWithHandler:completionHandler:)`](videocomposition(with_applyingcifilterswithhandler_completionhandler_)~5ff4f3.md) — Returns a new video composition that’s configured to apply Core Image filters to each video frame of the specified asset.
- [`init(propertiesOf:prototypeInstruction:)`](init(propertiesof_prototypeinstruction_)~9d233b.md) — Creates a mutable video composition with the specified asset properties and a prototype video composition instruction. *(deprecated)*
- [`init(asset:applyingCIFiltersWithHandler:)`](init(asset_applyingcifilterswithhandler_)~668b5f.md) — Creates a mutable video composition configured to apply Core Image filters to each video frame of the specified asset. *(deprecated)*
