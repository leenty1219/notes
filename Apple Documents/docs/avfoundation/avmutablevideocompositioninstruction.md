---
title: "AVMutableVideoCompositionInstruction"
path: /documentation/avfoundation/avmutablevideocompositioninstruction
url: https://developer.apple.com/documentation/avfoundation/avmutablevideocompositioninstruction
kind: class
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.7+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)"
---

# AVMutableVideoCompositionInstruction

*Class*

A mutable video composition instruction subclass.

**Availability:** iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.7+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)

```swift
class AVMutableVideoCompositionInstruction
```

## Overview

An [`AVVideoComposition`](avvideocomposition.md) object maintains an array of [`instructions`](avvideocomposition/instructions.md) to perform its composition.

## Topics

### Configuring the instructions

- [`backgroundColor`](avmutablevideocompositioninstruction/backgroundcolor.md) — The background color of the composition. *(deprecated)*
- [`layerInstructions`](avmutablevideocompositioninstruction/layerinstructions.md) — Instructions that specify how to layer and compose video frames from source tracks. *(deprecated)*
- [`timeRange`](avmutablevideocompositioninstruction/timerange.md) — The time range to which the instruction applies. *(deprecated)*
- [`enablePostProcessing`](avmutablevideocompositioninstruction/enablepostprocessing.md) — A Boolean value that indicates whether the instruction requires post processing. *(deprecated)*

### Configuring source tracks

- [`requiredSourceSampleDataTrackIDs`](avmutablevideocompositioninstruction/requiredsourcesampledatatrackids.md) — The track identifiers of source sample data that the compositor requires to compose frames for the instruction. *(deprecated)*

## Relationships

### Inherits From

- [`AVVideoCompositionInstruction`](avvideocompositioninstruction-swift.class.md) — An operation that a compositor performs.

### Conforms To

- [`AVVideoCompositionInstructionProtocol`](avvideocompositioninstructionprotocol.md) — A protocol that defines the interface for a video composition instruction.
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
- [`AVMutableVideoCompositionLayerInstruction`](avmutablevideocompositionlayerinstruction.md) — An object used to modify the transform, cropping, and opacity ramps applied to a given track in a mutable composition. *(deprecated)*
