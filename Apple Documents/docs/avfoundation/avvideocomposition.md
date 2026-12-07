---
title: "AVVideoComposition"
path: /documentation/avfoundation/avvideocomposition
url: https://developer.apple.com/documentation/avfoundation/avvideocomposition
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# AVVideoComposition

*Class*

An object that describes how to compose video frames at particular points in time.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
class AVVideoComposition
```

## Overview

If you use the built-in video compositor, the instructions a video composition contain can specify a spatial transformation, an opacity value, and a cropping rectangle for each video source. This values can vary over time by applying linear ramping functions.

You can create a custom video compositor by implementing the [`AVVideoCompositing`](avvideocompositing.md) protocol. The system provides the custom video compositor with pixel buffers for each of its video sources during playback, and can perform arbitrary graphical operations on them to produce visual output.

## Topics

### Creating a video composition

- [`init(configuration:)`](avvideocomposition/init(configuration_)~7890ba.md) — Initialize an AVVideoComposition with a configuration.
- [`AVVideoComposition.Configuration`](avvideocomposition/configuration.md) — Configurable properties for initializing a new AVVideoComposition instance.
- [`init(applyingFiltersTo:applier:)`](avvideocomposition/init(applyingfiltersto_applier_)~e33ebf.md) — Creates a video composition configured to apply Core Image filters to each video frame of the specified asset.
- [`videoComposition(with:applyingCIFiltersWithHandler:completionHandler:)`](avvideocomposition/videocomposition(with_applyingcifilterswithhandler_completionhandler_)~5ff4f3.md) — Returns a new video composition that’s configured to apply Core Image filters to each video frame of the specified asset. *(deprecated)*
- [`AVAsynchronousCIImageFilteringRequest`](avasynchronousciimagefilteringrequest.md) — An object that supports using Core Image filters to process an individual video frame in a video composition. *(deprecated)*
- [`AVCIImageFilteringParameters`](avciimagefilteringparameters.md)
- [`AVCIImageFilteringResult`](avciimagefilteringresult.md) — An output video frame processed with Core Image filtering.
- [`videoComposition(withPropertiesOf:completionHandler:)`](avvideocomposition/videocomposition(withpropertiesof_completionhandler_)~4e6abc.md) — Returns a new video composition that’s configured to present the video tracks of the specified asset.
- [`init(propertiesOf:)`](avvideocomposition/init(propertiesof_)~44748c.md) — Creates a video composition object configured to present the video tracks of the specified asset. *(deprecated)*
- [`init(asset:applyingCIFiltersWithHandler:)`](avvideocomposition/init(asset_applyingcifilterswithhandler_)~668b5f.md) — Creates a video composition configured to apply Core Image filters to each video frame of the specified asset. *(deprecated)*

### Inspecting the video composition

- [`renderSize`](avvideocomposition/rendersize.md) — The size at which the video composition should render.
- [`renderScale`](avvideocomposition/renderscale.md) — The scale at which the video composition should render.
- [`frameDuration`](avvideocomposition/frameduration.md) — A time interval for which the video composition should render composed video frames.
- [`animationTool`](avvideocomposition/animationtool.md) — A video composition tool to use with Core Animation in offline rendering.
- [`colorPrimaries`](avvideocomposition/colorprimaries.md) — The color primaries used for video composition.
- [`colorTransferFunction`](avvideocomposition/colortransferfunction.md) — The transfer function used for video composition.
- [`colorYCbCrMatrix`](avvideocomposition/colorycbcrmatrix.md) — The YCbCr matrix used for video composition.
- [`customVideoCompositorClass`](avvideocomposition/customvideocompositorclass.md) — A custom compositor class to use.
- [`outputBufferDescription`](avvideocomposition/outputbufferdescription-3ayt8.md) — The output buffers of the video composition can be specified with the outputBufferDescription. The value is an array of an array of CMTag objects that describes the output buffers.
- [`spatialVideoConfigurations`](avvideocomposition/spatialvideoconfigurations-80iab.md) — Indicates the spatial configurations that are available to associate with the output of the video composition.
- [`AVSpatialVideoConfiguration`](avspatialvideoconfiguration-swift.struct.md)

### Validating the time range

- [`isValid(for:assetDuration:timeRange:validationDelegate:)`](avvideocomposition/isvalid(for_assetduration_timerange_validationdelegate_)~f5a266.md) — Indicates whether the time ranges of the composition’s instructions conform to validation requirements.
- [`AVVideoCompositionValidationHandling`](avvideocompositionvalidationhandling.md) — Methods you can implement to indicate whether validation of a video composition should continue after specific errors are found.
- [`determineValidity(for:timeRange:validationDelegate:completionHandler:)`](avvideocomposition/determinevalidity(for_timerange_validationdelegate_completionhandler_)~31dd21.md) — Determines whether the time ranges of the composition’s instructions conform to validation requirements. *(deprecated)*
- [`isValid(for:timeRange:validationDelegate:)`](avvideocomposition/isvalid(for_timerange_validationdelegate_)~c94386.md) — Indicates whether the time ranges of the composition’s instructions conform to validation requirements. *(deprecated)*

### Reading instructions

- [`instructions`](avvideocomposition/instructions.md) — The video composition instructions.
- [`AVVideoCompositionInstructionProtocol`](avvideocompositioninstructionprotocol.md) — A protocol that defines the interface for a video composition instruction.

### Identifying source tracks

- [`sourceTrackIDForFrameTiming`](avvideocomposition/sourcetrackidforframetiming.md) — An identifier of the source track from which the video composition derives frame timing.
- [`sourceSampleDataTrackIDs`](avvideocomposition/sourcesampledatatrackids-2hgue.md) — The identifiers of source sample data tracks in the composition that the object requires to compose frames.

### Configuring HDR metadata

- [`perFrameHDRDisplayMetadataPolicy`](avvideocomposition/perframehdrdisplaymetadatapolicy-swift.property.md) — The policy for display of HDR display metadata on the rendered frame.
- [`AVVideoComposition.PerFrameHDRDisplayMetadataPolicy`](avvideocomposition/perframehdrdisplaymetadatapolicy-swift.struct.md) — A type that defines the policy for handling of per frame HDR metadata.

### Initializers

- [`init(propertiesOfAsset:)`](avvideocomposition/init(propertiesofasset_)~eb9e06.md) *(deprecated)*

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVMutableVideoComposition`](avmutablevideocomposition.md) — A mutable video composition subclass. *(deprecated)*

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSMutableCopying`](../foundation/nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Built-in video compositing

- [Editing and playing HDR video](editing-and-playing-hdr-video.md) — Support high-dynamic-range (HDR) video content in your app by using the HDR editing and playback capabilities of AVFoundation.
- [Debugging AVFoundation audio mixes, compositions, and video compositions](debugging-avfoundation-audio-mixes-compositions-and-video-compositions.md) — Resolve common problems when creating compositions, video compositions, and audio mixes.
- [`AVVideoCompositionInstruction`](avvideocompositioninstruction-swift.class.md) — An operation that a compositor performs.
- [`AVVideoCompositionLayerInstruction`](avvideocompositionlayerinstruction.md) — An object used to modify the transform, cropping, and opacity ramps applied to a given track in a composition.
- [`AVMutableVideoComposition`](avmutablevideocomposition.md) — A mutable video composition subclass. *(deprecated)*
- [`AVMutableVideoCompositionInstruction`](avmutablevideocompositioninstruction.md) — A mutable video composition instruction subclass. *(deprecated)*
- [`AVMutableVideoCompositionLayerInstruction`](avmutablevideocompositionlayerinstruction.md) — An object used to modify the transform, cropping, and opacity ramps applied to a given track in a mutable composition. *(deprecated)*
