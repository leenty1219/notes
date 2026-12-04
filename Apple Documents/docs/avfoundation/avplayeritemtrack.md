---
title: "AVPlayerItemTrack"
path: /documentation/avfoundation/avplayeritemtrack
url: https://developer.apple.com/documentation/avfoundation/avplayeritemtrack
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# AVPlayerItemTrack

*Class*

An object that represents the presentation state of an asset track during playback.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
@MainActor class AVPlayerItemTrack
```

## Mentioned in

- [Observing playback state in SwiftUI](observing-playback-state-in-swiftui.md)

## Topics

### Setting the enabled state

- [`isEnabled`](avplayeritemtrack/isenabled.md) — A Boolean value that indicates whether the player item presents the track’s media during playback.

### Configuring video properties

- [`currentVideoFrameRate`](avplayeritemtrack/currentvideoframerate.md) — The current frame rate of the video track as it plays.
- [`videoFieldMode`](avplayeritemtrack/videofieldmode.md) — A mode that specifies the handling of video frames that contain multiple fields.
- [`AVPlayerItemTrackVideoFieldModeDeinterlaceFields`](avplayeritemtrackvideofieldmodedeinterlacefields.md) — A video field mode that requests deinterlacing of video fields.

### Accessing the asset track

- [`assetTrack`](avplayeritemtrack/assettrack.md) — An asset track that provides the media for the player item track.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Observable`](../observation/observable.md) — A type that emits notifications to observers when underlying data changes.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Playback control

- [Observing playback state in SwiftUI](observing-playback-state-in-swiftui.md) — Keep your user interface in sync with state changes from playback objects.
- [Controlling the transport behavior of a player](controlling-the-transport-behavior-of-a-player.md) — Play, pause, and seek through a media presentation.
- [Creating a seamless multiview playback experience](creating-a-seamless-multiview-playback-experience.md) — Build advanced multiview playback experiences with the AVFoundation and AVRouting frameworks.
- [`AVPlayer`](avplayer.md) — An object that provides the interface to control the player’s transport behavior.
- [`AVPlayerItem`](avplayeritem.md) — An object that models the timing and presentation state of an asset during playback.
- [`AVQueuePlayer`](avqueueplayer.md) — An object that plays a sequence of player items.
- [`AVPlayerLooper`](avplayerlooper.md) — An object that loops media content using a queue player.
