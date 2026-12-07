---
title: "AVSynchronizedLayer"
path: /documentation/avfoundation/avsynchronizedlayer
url: https://developer.apple.com/documentation/avfoundation/avsynchronizedlayer
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# AVSynchronizedLayer

*Class*

A Core Animation layer that derives its timing from a player item so that you can synchronize layer animations with media playback.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
class AVSynchronizedLayer
```

## Overview

You can create an arbitrary number of synchronized layers from the same `AVPlayerItem` object.

A synchronized layer is similar to a [`CATransformLayer`](../quartzcore/catransformlayer.md) object in that it doesn’t display anything itself, it just confers state upon its layer subtree. `AVSynchronizedLayer` confers its timing state, synchronizing the timing of layers in its subtree with that of a player item.

Any `CoreAnimation` layer with animation property set that is added as a sublayer of `AVSynchronizedLayer` should set the animation’s [`beginTime`](../quartzcore/camediatiming/begintime.md) property to a non-zero positive value so animations will be interpreted on the player item’s timeline. `CoreAnimation` replaces the default `beginTime` of 0.0 with [`CACurrentMediaTime()`](../quartzcore/cacurrentmediatime().md). To start the animation from time 0, use a small positive value like [`AVCoreAnimationBeginTimeAtZero`](avcoreanimationbegintimeatzero.md).

You might use a layer as shown in the following example:

```objc
AVPlayerItem *playerItem = <#Get a player item#>;
CALayer *superLayer =  <#Get a layer#>;
// Set up a synchronized layer to sync the layer timing of its subtree
// with the playback of the playerItem/
AVSynchronizedLayer *syncLayer = [AVSynchronizedLayer synchronizedLayerWithPlayerItem:playerItem];
[syncLayer addSublayer:<#Another layer#>];    // These sublayers will be synchronized.
[superLayer addSublayer:syncLayer];
```

## Topics

### Creating a synchronized layer

- [`init(playerItem:)`](avsynchronizedlayer/init(playeritem_)~fbb30d.md) — Creates a new synchronized layer with timing synchronized with a given player item.

### Managing the player item

- [`playerItem`](avsynchronizedlayer/playeritem.md) — The player item to which the timing of the layer is synchronized.

### Supporting types

- [`AVCoreAnimationBeginTimeAtZero`](avcoreanimationbegintimeatzero.md) — A value that sets an animation begin time to `0`.

## Relationships

### Inherits From

- [`CALayer`](../quartzcore/calayer.md) — An object that manages image-based content and allows you to perform animations on that content.

### Conforms To

- [`CAMediaTiming`](../quartzcore/camediatiming.md) — Methods that model a hierarchical timing system, allowing objects to map time between their parent and local time.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Presentation

- [Monitoring playback progress in your app](monitoring-playback-progress-in-your-app.md) — Observe the playback of a media asset to update your app’s user-interface state.
- [Using HEVC video with alpha](using-hevc-video-with-alpha.md) — Play, write, and export HEVC video with an alpha channel to add overlay effects to your video processing.
- [`AVPlayerLayer`](avplayerlayer.md) — An object that presents the visual contents of a player object.
