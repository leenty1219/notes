---
title: "AVMutableVideoCompositionLayerInstruction"
path: /documentation/avfoundation/avmutablevideocompositionlayerinstruction
url: https://developer.apple.com/documentation/avfoundation/avmutablevideocompositionlayerinstruction
kind: class
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.7+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)"
---

# AVMutableVideoCompositionLayerInstruction

*Class*

An object used to modify the transform, cropping, and opacity ramps applied to a given track in a mutable composition.

**Availability:** iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.7+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)

```swift
class AVMutableVideoCompositionLayerInstruction
```

## Topics

### Creating an instruction

- [`init(assetTrack:)`](avmutablevideocompositionlayerinstruction/init(assettrack_)~98dd38.md) — Creates a new mutable video composition layer instruction for the given track. *(deprecated)*

### Configuring a track ID

- [`trackID`](avmutablevideocompositionlayerinstruction/trackid.md) — The track identifier of the source track to which the compositor applies the instruction. *(deprecated)*

### Managing properties

- [`setOpacity(_:at:)`](avmutablevideocompositionlayerinstruction/setopacity(__at_)~7661c0.md) — Sets the opacity value at a specific time within the time range of the instruction. *(deprecated)*
- [`setOpacityRamp(fromStartOpacity:toEndOpacity:timeRange:)`](avmutablevideocompositionlayerinstruction/setopacityramp(fromstartopacity_toendopacity_timerange_)~7e6fee.md) — Sets an opacity ramp to apply during a specified time range. *(deprecated)*
- [`setTransform(_:at:)`](avmutablevideocompositionlayerinstruction/settransform(__at_)~2d760b.md) — Sets the transform value at a time within the time range of the instruction. *(deprecated)*
- [`setTransformRamp(fromStart:toEnd:timeRange:)`](avmutablevideocompositionlayerinstruction/settransformramp(fromstart_toend_timerange_)~4dc67b.md) — Sets a transform ramp to apply during a given time range. *(deprecated)*

### Setting crop rectangle values

- [`setCropRectangle(_:at:)`](avmutablevideocompositionlayerinstruction/setcroprectangle(__at_)~c8ecc3.md) — Sets the crop rectangle  value at a time within the time range of the instruction. *(deprecated)*
- [`setCropRectangleRamp(fromStartCropRectangle:toEndCropRectangle:timeRange:)`](avmutablevideocompositionlayerinstruction/setcroprectangleramp(fromstartcroprectangle_toendcroprectangle_timerange_)~b71068.md) — Sets a crop rectangle ramp to apply during the specified time range. *(deprecated)*

## Relationships

### Inherits From

- [`AVVideoCompositionLayerInstruction`](avvideocompositionlayerinstruction.md) — An object used to modify the transform, cropping, and opacity ramps applied to a given track in a composition.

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
- [`AVVideoCompositionLayerInstruction`](avvideocompositionlayerinstruction.md) — An object used to modify the transform, cropping, and opacity ramps applied to a given track in a composition.
- [`AVMutableVideoComposition`](avmutablevideocomposition.md) — A mutable video composition subclass. *(deprecated)*
- [`AVMutableVideoCompositionInstruction`](avmutablevideocompositioninstruction.md) — A mutable video composition instruction subclass. *(deprecated)*
