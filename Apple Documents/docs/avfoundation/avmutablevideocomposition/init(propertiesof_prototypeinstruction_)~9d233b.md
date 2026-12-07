---
title: "init(propertiesOf:prototypeInstruction:)"
path: /documentation/avfoundation/avmutablevideocomposition/init(propertiesof:prototypeinstruction:)
url: https://developer.apple.com/documentation/avfoundation/avmutablevideocomposition/init(propertiesof:prototypeinstruction:)
kind: init
module: AVFoundation
platforms: "iOS 13.0+ (deprecated 18.0), iPadOS 13.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.15+ (deprecated 15.0), tvOS 13.0+ (deprecated 18.0)"
---

# init(propertiesOf:prototypeInstruction:)

*Initializer*

Creates a mutable video composition with the specified asset properties and a prototype video composition instruction.

**Availability:** iOS 13.0+ (deprecated 18.0), iPadOS 13.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.15+ (deprecated 15.0), tvOS 13.0+ (deprecated 18.0)

```swift
init(propertiesOf asset: AVAsset, prototypeInstruction: AVVideoCompositionInstruction)
```

## Parameters

- `asset`: The asset for which to create a video composition. Load the asset’s [`duration`](../avasset/duration.md) and [`tracks`](../avasset/tracks.md) properties before invoking this method.
- `prototypeInstruction`: A video composition instruction to use as a prototype.

## See Also

### Creating a video composition

- [`videoComposition(withPropertiesOf:completionHandler:)`](videocomposition(withpropertiesof_completionhandler_)~4e6abc.md) — Returns a new video composition that’s configured to present the video tracks of the specified asset. *(deprecated)*
- [`videoComposition(withPropertiesOf:prototypeInstruction:completionHandler:)`](videocomposition(withpropertiesof_prototypeinstruction_completionhandler_)~f00f19.md) — Returns a new mutable video composition with the specified asset properties and a prototype video composition instruction. *(deprecated)*
- [`videoComposition(with:applyingCIFiltersWithHandler:completionHandler:)`](videocomposition(with_applyingcifilterswithhandler_completionhandler_)~5ff4f3.md) — Returns a new video composition that’s configured to apply Core Image filters to each video frame of the specified asset.
- [`init(propertiesOf:)`](init(propertiesof_)~44748c.md) — Creates a mutable video composition with the specified asset properties. *(deprecated)*
- [`init(asset:applyingCIFiltersWithHandler:)`](init(asset_applyingcifilterswithhandler_)~668b5f.md) — Creates a mutable video composition configured to apply Core Image filters to each video frame of the specified asset. *(deprecated)*
