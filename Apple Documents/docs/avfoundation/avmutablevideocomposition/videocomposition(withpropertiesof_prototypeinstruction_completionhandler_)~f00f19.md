---
title: "videoComposition(withPropertiesOf:prototypeInstruction:completionHandler:)"
path: /documentation/avfoundation/avmutablevideocomposition/videocomposition(withpropertiesof:prototypeinstruction:completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avmutablevideocomposition/videocomposition(withpropertiesof:prototypeinstruction:completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 16.0+ (deprecated 26.0), iPadOS 16.0+ (deprecated 26.0), Mac Catalyst 16.0+ (deprecated 26.0), macOS 13.0+ (deprecated 26.0), tvOS 16.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)"
---

# videoComposition(withPropertiesOf:prototypeInstruction:completionHandler:)

*Type Method*

Returns a new mutable video composition with the specified asset properties and a prototype video composition instruction.

**Availability:** iOS 16.0+ (deprecated 26.0), iPadOS 16.0+ (deprecated 26.0), Mac Catalyst 16.0+ (deprecated 26.0), macOS 13.0+ (deprecated 26.0), tvOS 16.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)

```swift
class func videoComposition(withPropertiesOf asset: AVAsset, prototypeInstruction: AVVideoCompositionInstruction, completionHandler: @escaping @Sendable (AVMutableVideoComposition?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

```swift
class func videoComposition(withPropertiesOf asset: AVAsset, prototypeInstruction: AVVideoCompositionInstruction) async throws -> AVMutableVideoComposition
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

## Parameters

- `asset`: The asset for which to create a video composition. Load the asset’s [`duration`](../avasset/duration.md) and [`tracks`](../avasset/tracks.md) properties before invoking this method.
- `prototypeInstruction`: A video composition instruction to use as a prototype.
- `completionHandler`: A block the system calls when it finishes creating the new video composition.

## See Also

### Creating a video composition

- [`videoComposition(withPropertiesOf:completionHandler:)`](videocomposition(withpropertiesof_completionhandler_)~4e6abc.md) — Returns a new video composition that’s configured to present the video tracks of the specified asset. *(deprecated)*
- [`videoComposition(with:applyingCIFiltersWithHandler:completionHandler:)`](videocomposition(with_applyingcifilterswithhandler_completionhandler_)~5ff4f3.md) — Returns a new video composition that’s configured to apply Core Image filters to each video frame of the specified asset.
- [`init(propertiesOf:)`](init(propertiesof_)~44748c.md) — Creates a mutable video composition with the specified asset properties. *(deprecated)*
- [`init(propertiesOf:prototypeInstruction:)`](init(propertiesof_prototypeinstruction_)~9d233b.md) — Creates a mutable video composition with the specified asset properties and a prototype video composition instruction. *(deprecated)*
- [`init(asset:applyingCIFiltersWithHandler:)`](init(asset_applyingcifilterswithhandler_)~668b5f.md) — Creates a mutable video composition configured to apply Core Image filters to each video frame of the specified asset. *(deprecated)*
