---
title: "AVVideoCompositionLayerInstruction"
path: /documentation/avfoundation/avvideocompositionlayerinstruction
url: https://developer.apple.com/documentation/avfoundation/avvideocompositionlayerinstruction
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# AVVideoCompositionLayerInstruction

*Class*

An object used to modify the transform, cropping, and opacity ramps applied to a given track in a composition.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
class AVVideoCompositionLayerInstruction
```

## Topics

### Creating a layer instruction

- [`init(configuration:)`](avvideocompositionlayerinstruction/init(configuration_)~7890ba.md) — Initialize an AVVideoCompositionLayerInstruction with a configuration.
- [`AVVideoCompositionLayerInstruction.Configuration`](avvideocompositionlayerinstruction/configuration.md) — Configurable properties for initializing a new AVVideoCompositionLayerInstruction instance.

### Getting the track ID

- [`trackID`](avvideocompositionlayerinstruction/trackid.md) — The track identifier of the source track to which the compositor will apply the instruction.

### Getting opacity, transform, and cropping ramps

- [`cropRectangleRamp(at:)`](avvideocompositionlayerinstruction/croprectangleramp(at_)~b093a3.md) — Obtains the crop rectangle ramp that includes the specified time.
- [`AVVideoCompositionLayerInstruction.CropRectangleRamp`](avvideocompositionlayerinstruction/croprectangleramp.md)
- [`getCropRectangleRamp(for:startCropRectangle:endCropRectangle:timeRange:)`](avvideocompositionlayerinstruction/getcroprectangleramp(for_startcroprectangle_endcroprectangle_timerange_)~37b3e8.md) — Obtains the crop rectangle ramp that includes the specified time.
- [`opacityRamp(at:)`](avvideocompositionlayerinstruction/opacityramp(at_)~12c891.md) — Obtains the opacity ramp that includes a specified time.
- [`AVVideoCompositionLayerInstruction.OpacityRamp`](avvideocompositionlayerinstruction/opacityramp.md)
- [`getOpacityRamp(for:startOpacity:endOpacity:timeRange:)`](avvideocompositionlayerinstruction/getopacityramp(for_startopacity_endopacity_timerange_)~b426e2.md) — Obtains the opacity ramp that includes a specified time.
- [`transformRamp(at:)`](avvideocompositionlayerinstruction/transformramp(at_)~4a5463.md) — Obtains the transform ramp that includes a specified time.
- [`AVVideoCompositionLayerInstruction.TransformRamp`](avvideocompositionlayerinstruction/transformramp.md)
- [`getTransformRamp(for:start:end:timeRange:)`](avvideocompositionlayerinstruction/gettransformramp(for_start_end_timerange_)~f86bac.md) — Obtains the transform ramp that includes a specified time.

### Initializers

- [`init(coder:)`](avvideocompositionlayerinstruction/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVMutableVideoCompositionLayerInstruction`](avmutablevideocompositionlayerinstruction.md) — An object used to modify the transform, cropping, and opacity ramps applied to a given track in a mutable composition. *(deprecated)*

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSMutableCopying`](../foundation/nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Built-in video compositing

- [Editing and playing HDR video](editing-and-playing-hdr-video.md) — Support high-dynamic-range (HDR) video content in your app by using the HDR editing and playback capabilities of AVFoundation.
- [Debugging AVFoundation audio mixes, compositions, and video compositions](debugging-avfoundation-audio-mixes-compositions-and-video-compositions.md) — Resolve common problems when creating compositions, video compositions, and audio mixes.
- [`AVVideoComposition`](avvideocomposition.md) — An object that describes how to compose video frames at particular points in time.
- [`AVVideoCompositionInstruction`](avvideocompositioninstruction-swift.class.md) — An operation that a compositor performs.
- [`AVMutableVideoComposition`](avmutablevideocomposition.md) — A mutable video composition subclass. *(deprecated)*
- [`AVMutableVideoCompositionInstruction`](avmutablevideocompositioninstruction.md) — A mutable video composition instruction subclass. *(deprecated)*
- [`AVMutableVideoCompositionLayerInstruction`](avmutablevideocompositionlayerinstruction.md) — An object used to modify the transform, cropping, and opacity ramps applied to a given track in a mutable composition. *(deprecated)*
