---
title: "AVMutableVideoComposition"
path: /documentation/avfoundation/avmutablevideocomposition
url: https://developer.apple.com/documentation/avfoundation/avmutablevideocomposition
kind: class
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.7+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)"
---

# AVMutableVideoComposition

*Class*

A mutable video composition subclass.

**Availability:** iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.7+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)

```swift
class AVMutableVideoComposition
```

## Overview

If you use the built-in video compositor, the instructions a video composition contain can specify a spatial transformation, an opacity value, and a cropping rectangle for each video source. This values can vary over time by applying linear ramping functions.

You can create a custom video compositor by implementing the [`AVVideoCompositing`](avvideocompositing.md) protocol. The system provides the custom video compositor with pixel buffers for each of its video sources during playback, and can perform arbitrary graphical operations on them to produce visual output.

## Topics

### Creating a video composition

- [`videoComposition(withPropertiesOf:completionHandler:)`](avmutablevideocomposition/videocomposition(withpropertiesof_completionhandler_)~4e6abc.md) — Returns a new video composition that’s configured to present the video tracks of the specified asset. *(deprecated)*
- [`videoComposition(withPropertiesOf:prototypeInstruction:completionHandler:)`](avmutablevideocomposition/videocomposition(withpropertiesof_prototypeinstruction_completionhandler_)~f00f19.md) — Returns a new mutable video composition with the specified asset properties and a prototype video composition instruction. *(deprecated)*
- [`videoComposition(with:applyingCIFiltersWithHandler:completionHandler:)`](avmutablevideocomposition/videocomposition(with_applyingcifilterswithhandler_completionhandler_)~5ff4f3.md) — Returns a new video composition that’s configured to apply Core Image filters to each video frame of the specified asset.
- [`init(propertiesOf:)`](avmutablevideocomposition/init(propertiesof_)~44748c.md) — Creates a mutable video composition with the specified asset properties. *(deprecated)*
- [`init(propertiesOf:prototypeInstruction:)`](avmutablevideocomposition/init(propertiesof_prototypeinstruction_)~9d233b.md) — Creates a mutable video composition with the specified asset properties and a prototype video composition instruction. *(deprecated)*
- [`init(asset:applyingCIFiltersWithHandler:)`](avmutablevideocomposition/init(asset_applyingcifilterswithhandler_)~668b5f.md) — Creates a mutable video composition configured to apply Core Image filters to each video frame of the specified asset. *(deprecated)*

### Configuring video composition properties

- [`frameDuration`](avmutablevideocomposition/frameduration.md) — A time interval for which the video composition should render composed video frames. *(deprecated)*
- [`renderSize`](avmutablevideocomposition/rendersize.md) — The size at which the video composition should render. *(deprecated)*
- [`renderScale`](avmutablevideocomposition/renderscale.md) — The scale at which the video composition should render. *(deprecated)*
- [`animationTool`](avmutablevideocomposition/animationtool.md) — A video composition tool to use with Core Animation in offline rendering. *(deprecated)*

### Specifying composition instructions

- [`instructions`](avmutablevideocomposition/instructions.md) — The video composition instructions. *(deprecated)*
- [`AVVideoCompositionInstructionProtocol`](avvideocompositioninstructionprotocol.md) — A protocol that defines the interface for a video composition instruction.

### Configuring HDR metadata

- [`perFrameHDRDisplayMetadataPolicy`](avmutablevideocomposition/perframehdrdisplaymetadatapolicy.md) — Configures the policy for display of HDR display metadata on the rendered frame.
- [`AVVideoComposition.PerFrameHDRDisplayMetadataPolicy`](avvideocomposition/perframehdrdisplaymetadatapolicy-swift.struct.md) — A type that defines the policy for handling of per frame HDR metadata.

### Configuring color

- [`colorPrimaries`](avmutablevideocomposition/colorprimaries.md) — The color primaries used for video composition.
- [`colorTransferFunction`](avmutablevideocomposition/colortransferfunction.md) — The transfer function used for video composition.
- [`colorYCbCrMatrix`](avmutablevideocomposition/colorycbcrmatrix.md) — The YCbCr matrix used for video composition.

### Identifying source tracks

- [`sourceTrackIDForFrameTiming`](avmutablevideocomposition/sourcetrackidforframetiming.md) — An identifier of the source track from which the video composition derives frame timing. *(deprecated)*
- [`sourceSampleDataTrackIDs`](avmutablevideocomposition/sourcesampledatatrackids-7i02t.md) — The identifiers of source sample data tracks in the composition that the object requires to compose frames.

### Specifying a custom compositor

- [`customVideoCompositorClass`](avmutablevideocomposition/customvideocompositorclass.md) — The custom compositor class to use. *(deprecated)*

### Initializers

- [`init(propertiesOfAsset:prototypeInstruction:)`](avmutablevideocomposition/init(propertiesofasset_prototypeinstruction_)~6e87f0.md) *(deprecated)*

## Relationships

### Inherits From

- [`AVVideoComposition`](avvideocomposition.md) — An object that describes how to compose video frames at particular points in time.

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
- [`AVVideoComposition`](avvideocomposition.md) — An object that describes how to compose video frames at particular points in time.
- [`AVVideoCompositionInstruction`](avvideocompositioninstruction-swift.class.md) — An operation that a compositor performs.
- [`AVVideoCompositionLayerInstruction`](avvideocompositionlayerinstruction.md) — An object used to modify the transform, cropping, and opacity ramps applied to a given track in a composition.
- [`AVMutableVideoCompositionInstruction`](avmutablevideocompositioninstruction.md) — A mutable video composition instruction subclass. *(deprecated)*
- [`AVMutableVideoCompositionLayerInstruction`](avmutablevideocompositionlayerinstruction.md) — An object used to modify the transform, cropping, and opacity ramps applied to a given track in a mutable composition. *(deprecated)*
