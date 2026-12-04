---
title: "AVAsynchronousCIImageFilteringRequest"
path: /documentation/avfoundation/avasynchronousciimagefilteringrequest
url: https://developer.apple.com/documentation/avfoundation/avasynchronousciimagefilteringrequest
kind: class
module: AVFoundation
platforms: "iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.11+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# AVAsynchronousCIImageFilteringRequest

*Class*

An object that supports using Core Image filters to process an individual video frame in a video composition.

**Availability:** iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.11+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
class AVAsynchronousCIImageFilteringRequest
```

## Overview

You use this class when creating a composition for Core Image filtering with the [`init(asset:applyingCIFiltersWithHandler:)`](avvideocomposition/init(asset_applyingcifilterswithhandler_)~668b5f.md) method. In that method call, you provide a block to be called by AVFoundation as it processes each frame of video, and the block’s sole parameter is a [`AVAsynchronousCIImageFilteringRequest`](avasynchronousciimagefilteringrequest.md) object. Use that object both to the video frame image to be filtered and allows you to return a filtered image to AVFoundation for display or export. The code listing below shows an example of applying a filter to an asset.

**Swift**

```swift
guard let filter = CIFilter(name: "CIGaussianBlur") else { return }
let composition = AVVideoComposition(asset: asset) { request in
    // Clamp to avoid blurring transparent pixels at the image edges.
    let source = request.sourceImage.clampedToExtent()
    filter.setValue(source, forKey: kCIInputImageKey)

    // Vary filter parameters based on the video timing.
    let seconds = CMTimeGetSeconds(request.compositionTime)
    filter.setValue(seconds * 10.0, forKey: kCIInputRadiusKey)
            
    // Crop the blurred output to the bounds of the original image.
    if let output = filter.outputImage?.cropped(to: request.sourceImage.extent) {
        request.finish(with: output, context: nil)
    } else {
        request.finish(with: AppError.customError)
    }
}
```

**Objective-C**

```objc
CIFilter *filter = [CIFilter filterWithName:@"CIGaussianBlur"];
AVVideoComposition *composition = [AVVideoComposition videoCompositionWithAsset: asset
    applyingCIFiltersWithHandler:^(AVAsynchronousCIImageFilteringRequest *request){
        // Clamp to avoid blurring transparent pixels at the image edges
        CIImage *source = [request.sourceImage imageByClampingToExtent];
        [filter setValue:source forKey:kCIInputImageKey];
 
        // Vary filter parameters based on video timing
        Float64 seconds = CMTimeGetSeconds(request.compositionTime);
        [filter setValue:seconds * 10.0 forKey:kCIInputRadiusKey];
 
        // Crop the blurred output to the bounds of the original image
        CIImage *output = [filter.outputImage imageByCroppingToRect:request.sourceImage.extent];
 
        // Provide the filter output to the composition
        [request finishWithImage:output context:nil];
    }];
```

> **Tip**
>
>  To use the created video composition for playback, create an [`AVPlayerItem`](avplayeritem.md) object from the same asset used as the composition’s source, then assign the composition to the player item’s [`videoComposition`](avplayeritem/videocomposition.md) property. To export the composition to a new movie file, create an [`AVAssetExportSession`](avassetexportsession.md) object from the same source asset, then assign the composition to the export session’s [`videoComposition`](avassetexportsession/videocomposition.md) property.

## Topics

### Getting the image to be filtered

- [`sourceImage`](avasynchronousciimagefilteringrequest/sourceimage.md) — The current video frame image. *(deprecated)*

### Getting contextual information for filtering

- [`compositionTime`](avasynchronousciimagefilteringrequest/compositiontime.md) — The time in the video composition corresponding to the frame being processed. *(deprecated)*
- [`renderSize`](avasynchronousciimagefilteringrequest/rendersize.md) — The width and height, in pixels, of the frame being processed. *(deprecated)*

### Returning the filtered image

- [`finish(with:context:)`](avasynchronousciimagefilteringrequest/finish(with_context_)~07d9e0.md) — Provides the filtered video frame image to AVFoundation for further processing or display. *(deprecated)*
- [`finish(with:)`](avasynchronousciimagefilteringrequest/finish(with_)~278a92.md) — Notifies AVFoundation that you cannot fulfill the image filtering request. *(deprecated)*

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Creating a video composition

- [`init(configuration:)`](avvideocomposition/init(configuration_)~7890ba.md) — Initialize an AVVideoComposition with a configuration.
- [`AVVideoComposition.Configuration`](avvideocomposition/configuration.md) — Configurable properties for initializing a new AVVideoComposition instance.
- [`init(applyingFiltersTo:applier:)`](avvideocomposition/init(applyingfiltersto_applier_)~e33ebf.md) — Creates a video composition configured to apply Core Image filters to each video frame of the specified asset.
- [`videoComposition(with:applyingCIFiltersWithHandler:completionHandler:)`](avvideocomposition/videocomposition(with_applyingcifilterswithhandler_completionhandler_)~5ff4f3.md) — Returns a new video composition that’s configured to apply Core Image filters to each video frame of the specified asset. *(deprecated)*
- [`AVCIImageFilteringParameters`](avciimagefilteringparameters.md)
- [`AVCIImageFilteringResult`](avciimagefilteringresult.md) — An output video frame processed with Core Image filtering.
- [`videoComposition(withPropertiesOf:completionHandler:)`](avvideocomposition/videocomposition(withpropertiesof_completionhandler_)~4e6abc.md) — Returns a new video composition that’s configured to present the video tracks of the specified asset.
- [`init(propertiesOf:)`](avvideocomposition/init(propertiesof_)~44748c.md) — Creates a video composition object configured to present the video tracks of the specified asset. *(deprecated)*
- [`init(asset:applyingCIFiltersWithHandler:)`](avvideocomposition/init(asset_applyingcifilterswithhandler_)~668b5f.md) — Creates a video composition configured to apply Core Image filters to each video frame of the specified asset. *(deprecated)*
