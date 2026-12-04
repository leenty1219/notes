---
title: "AVQueuePlayer"
path: /documentation/avfoundation/avqueueplayer
url: https://developer.apple.com/documentation/avfoundation/avqueueplayer
kind: class
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# AVQueuePlayer

*Class*

An object that plays a sequence of player items.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class AVQueuePlayer
```

## Mentioned in

- [Implementing simple enhanced buffering for your content](implementing-simple-enhanced-buffering-for-your-content.md)
- [Observing playback state in SwiftUI](observing-playback-state-in-swiftui.md)
- [Supporting AirPlay in your app](supporting-airplay-in-your-app.md)

## Overview

Use an instance of this class to manage a queue of player items.

## Topics

### Creating a queue player

- [`init(items:)`](avqueueplayer/init(items_)~a59d7f.md) — Creates an object that plays a queue of items.

### Managing the player queue

- [`items()`](avqueueplayer/items().md) — Returns an array of the currently enqueued items.
- [`advanceToNextItem()`](avqueueplayer/advancetonextitem().md) — Ends playback of the current item and starts playback of the next item in the player’s queue.
- [`canInsert(_:after:)`](avqueueplayer/caninsert(__after_)~84d589.md) — Returns a Boolean value that indicates whether you can insert a player item into the player’s queue.
- [`insert(_:after:)`](avqueueplayer/insert(__after_)~2f0901.md) — Inserts a player item after another player item in the queue.
- [`remove(_:)`](avqueueplayer/remove(__)~429b14.md) — Removes a given player item from the queue.
- [`removeAllItems()`](avqueueplayer/removeallitems().md) — Removes all player items from the queue.

## Relationships

### Inherits From

- [`AVPlayer`](avplayer.md) — An object that provides the interface to control the player’s transport behavior.

### Conforms To

- [`AVRoutingPlaybackParticipant`](../avrouting/avroutingplaybackparticipant.md) — A protocol for objects that participate in playback routing arbitration.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Observable`](../observation/observable.md) — A type that emits notifications to observers when underlying data changes.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Playback control

- [Observing playback state in SwiftUI](observing-playback-state-in-swiftui.md) — Keep your user interface in sync with state changes from playback objects.
- [Controlling the transport behavior of a player](controlling-the-transport-behavior-of-a-player.md) — Play, pause, and seek through a media presentation.
- [Creating a seamless multiview playback experience](creating-a-seamless-multiview-playback-experience.md) — Build advanced multiview playback experiences with the AVFoundation and AVRouting frameworks.
- [`AVPlayer`](avplayer.md) — An object that provides the interface to control the player’s transport behavior.
- [`AVPlayerItem`](avplayeritem.md) — An object that models the timing and presentation state of an asset during playback.
- [`AVPlayerItemTrack`](avplayeritemtrack.md) — An object that represents the presentation state of an asset track during playback.
- [`AVPlayerLooper`](avplayerlooper.md) — An object that loops media content using a queue player.
