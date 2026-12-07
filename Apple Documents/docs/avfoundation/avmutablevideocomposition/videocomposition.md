---
title: "videoComposition"
path: /documentation/avfoundation/avmutablevideocomposition/videocomposition
url: https://developer.apple.com/documentation/avfoundation/avmutablevideocomposition/videocomposition
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# videoComposition

*Type Method*

Creates a new mutable video composition.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```occ
+ (AVMutableVideoComposition *) videoComposition;
```

## Return Value

A newly created and initialized instance of `AVMutableVideoComposition`.

## Discussion

The returned `AVMutableVideoComposition` has the following properties:

- A [`frameDuration`](frameduration.md) of [`zero`](../../coremedia/cmtime/zero.md).
- A [`renderSize`](rendersize.md) of `{0.0, 0.0}`.
- A `nil` array of [`instructions`](instructions.md).
- The [`animationTool`](animationtool.md) property set to `nil`.

## See Also

### Creating a video composition

- [`videoComposition(withPropertiesOf:completionHandler:)`](videocomposition(withpropertiesof_completionhandler_)~4e6abc.md) — Returns a new video composition that’s configured to present the video tracks of the specified asset. *(deprecated)*
- [`videoComposition(withPropertiesOf:prototypeInstruction:completionHandler:)`](videocomposition(withpropertiesof_prototypeinstruction_completionhandler_)~f00f19.md) — Returns a new mutable video composition with the specified asset properties and a prototype video composition instruction. *(deprecated)*
- [`videoComposition(with:applyingCIFiltersWithHandler:completionHandler:)`](videocomposition(with_applyingcifilterswithhandler_completionhandler_)~5ff4f3.md) — Returns a new video composition that’s configured to apply Core Image filters to each video frame of the specified asset.
- [`init(propertiesOf:)`](init(propertiesof_)~44748c.md) — Creates a mutable video composition with the specified asset properties. *(deprecated)*
- [`init(propertiesOf:prototypeInstruction:)`](init(propertiesof_prototypeinstruction_)~9d233b.md) — Creates a mutable video composition with the specified asset properties and a prototype video composition instruction. *(deprecated)*
- [`init(asset:applyingCIFiltersWithHandler:)`](init(asset_applyingcifilterswithhandler_)~668b5f.md) — Creates a mutable video composition configured to apply Core Image filters to each video frame of the specified asset. *(deprecated)*
