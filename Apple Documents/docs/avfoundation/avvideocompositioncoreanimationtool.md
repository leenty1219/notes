---
title: "AVVideoCompositionCoreAnimationTool"
path: /documentation/avfoundation/avvideocompositioncoreanimationtool
url: https://developer.apple.com/documentation/avfoundation/avvideocompositioncoreanimationtool
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# AVVideoCompositionCoreAnimationTool

*Class*

An object used to incorporate Core Animation into a video composition.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
class AVVideoCompositionCoreAnimationTool
```

## Overview

Any animations will be interpreted on the video’s timeline, not real-time, so you should:

1. Set animations’ [`beginTime`](../quartzcore/camediatiming/begintime.md) property to [`AVCoreAnimationBeginTimeAtZero`](avcoreanimationbegintimeatzero.md) rather than `0` (which CoreAnimation replaces with [`CACurrentMediaTime()`](../quartzcore/cacurrentmediatime().md));
2. Set [`isRemovedOnCompletion`](../quartzcore/caanimation/isremovedoncompletion.md) to [`false`](../swift/false.md) on animations so they are not automatically removed;
3. Avoid using layers that are associated with [`UIView`](../uikit/uiview.md) objects.

## Topics

### Creating a composition tool

- [`init(additionalLayer:asTrackID:)`](avvideocompositioncoreanimationtool/init(additionallayer_astrackid_)~7c711f.md) — Adds a Core Animation layer to the video composition.
- [`init(postProcessingAsVideoLayer:in:)`](avvideocompositioncoreanimationtool/init(postprocessingasvideolayer_in_)~8c5a46.md) — Composes the composited video frame with a Core Animation layer. *(deprecated)*
- [`init(postProcessingAsVideoLayers:in:)`](avvideocompositioncoreanimationtool/init(postprocessingasvideolayers_in_)~f254b1.md) — Composes the composited video frames with the Core Animation layer.
- [`init(configuration:)`](avvideocompositioncoreanimationtool/init(configuration_)~7890ba.md) — Compose the composited video frames with the Core Animation layer.
- [`AVVideoCompositionCoreAnimationTool.Configuration`](avvideocompositioncoreanimationtool/configuration.md) — Configurable properties for initializing a new AVVideoCompositionCoreAnimationTool instance.

### Initializers

- [`init(postProcessingAsVideoLayer:inLayer:)`](avvideocompositioncoreanimationtool/init(postprocessingasvideolayer_inlayer_)~d60851.md) *(deprecated)*
- [`init(postProcessingAsVideoLayers:inLayer:)`](avvideocompositioncoreanimationtool/init(postprocessingasvideolayers_inlayer_)~1778c7.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
