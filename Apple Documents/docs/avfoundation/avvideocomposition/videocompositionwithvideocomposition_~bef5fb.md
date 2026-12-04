---
title: "videoCompositionWithVideoComposition:"
path: /documentation/avfoundation/avvideocomposition/videocompositionwithvideocomposition:
url: https://developer.apple.com/documentation/avfoundation/avvideocomposition/videocompositionwithvideocomposition:
kind: method
module: AVFoundation
---

# videoCompositionWithVideoComposition:

*Type Method*

Pass-through initializer, for internal use in AVFoundation only

```occ
+ (AVVideoComposition *) videoCompositionWithVideoComposition:(AVVideoComposition *) videoComposition;
```

## See Also

### Creating a video composition

- [`videoComposition(with:applyingCIFiltersWithHandler:completionHandler:)`](videocomposition(with_applyingcifilterswithhandler_completionhandler_)~5ff4f3.md) — Returns a new video composition that’s configured to apply Core Image filters to each video frame of the specified asset. *(deprecated)*
- [`AVAsynchronousCIImageFilteringRequest`](../avasynchronousciimagefilteringrequest.md) — An object that supports using Core Image filters to process an individual video frame in a video composition. *(deprecated)*
- [`videoComposition(withPropertiesOf:completionHandler:)`](videocomposition(withpropertiesof_completionhandler_)~4e6abc.md) — Returns a new video composition that’s configured to present the video tracks of the specified asset.
- [`init(propertiesOf:)`](init(propertiesof_)~44748c.md) — Creates a video composition object configured to present the video tracks of the specified asset. *(deprecated)*
- [`init(asset:applyingCIFiltersWithHandler:)`](init(asset_applyingcifilterswithhandler_)~668b5f.md) — Creates a video composition configured to apply Core Image filters to each video frame of the specified asset. *(deprecated)*
