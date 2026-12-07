---
title: "AVDelegatingPlaybackCoordinator"
path: /documentation/avfoundation/avdelegatingplaybackcoordinator
url: https://developer.apple.com/documentation/avfoundation/avdelegatingplaybackcoordinator
kind: class
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# AVDelegatingPlaybackCoordinator

*Class*

A playback coordinator subclass that coordinates the playback of custom player objects in a connected group.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
class AVDelegatingPlaybackCoordinator
```

## Overview

This object coordinates the state of custom player objects, such as those that render media using [`AVSampleBufferDisplayLayer`](avsamplebufferdisplaylayer.md) and [`AVSampleBufferAudioRenderer`](avsamplebufferaudiorenderer.md), or that play audio using [`AVAudioEngine`](../avfaudio/avaudioengine.md).

Adopt the [`AVPlaybackCoordinatorPlaybackControlDelegate`](avplaybackcoordinatorplaybackcontroldelegate.md) protocol so that your app responds to playback commands from the coordinator. The commands provide the details of a requested state change so you can control your player object accordingly.

![A diagram representing two devices that each contain representations of the app, AVDelegatingPlaybackCoordinator, playback control delegate, and custom playback object relationships. The two AVDelegatingPlaybackCoordinator items have a two-way dotted-line connection between the two devices.](https://developer.apple.com/images/com.apple.avfoundation/media-3783472@2x.png)

## Topics

### Creating a coordinator

- [`init(playbackControlDelegate:)`](avdelegatingplaybackcoordinator/init(playbackcontroldelegate_)~66910c.md) — Creates a playback coordinator for a custom playback object.
- [`AVPlaybackCoordinatorPlaybackControlDelegate`](avplaybackcoordinatorplaybackcontroldelegate.md) — A protocol that defines the method to implement to respond to playback commands from the playback coordinator.

### Identifying items

- [`currentItemIdentifier`](avdelegatingplaybackcoordinator/currentitemidentifier.md) — An identifier of the current item.

### Accessing the delegate

- [`playbackControlDelegate`](avdelegatingplaybackcoordinator/playbackcontroldelegate.md) — The delegate object for the playback coordinator.

### Coordinating state changes

- [`coordinateRateChange(to:options:)`](avdelegatingplaybackcoordinator/coordinateratechange(to_options_)~e8cfa2.md) — Coordinates a rate change across all participants, waiting for others to become ready, if necessary.
- [`coordinateSeek(to:options:)`](avdelegatingplaybackcoordinator/coordinateseek(to_options_)~815a07.md) — Coordinates a seek to the specified time for all connected participants.
- [`transitionToItem(withIdentifier:proposingInitialTimingBasedOn:)`](avdelegatingplaybackcoordinator/transitiontoitem(withidentifier_proposinginitialtimingbasedon_)~e945ca.md) — Tells the coordinator to transition to a new item.
- [`reapplyCurrentItemStateToPlaybackControlDelegate()`](avdelegatingplaybackcoordinator/reapplycurrentitemstatetoplaybackcontroldelegate().md) — Tells the coordinator to reissue current play state commands to synchronize the current item to the state of other participants.
- [`AVDelegatingPlaybackCoordinatorSeekOptions`](avdelegatingplaybackcoordinatorseekoptions.md) — Constants that define seek options.
- [`AVDelegatingPlaybackCoordinatorRateChangeOptions`](avdelegatingplaybackcoordinatorratechangeoptions.md) — Constants that define rate change options.

### Playback commands

- [`AVDelegatingPlaybackCoordinatorPlaybackControlCommand`](avdelegatingplaybackcoordinatorplaybackcontrolcommand.md) — An abstract superclass for playback commands.
- [`AVDelegatingPlaybackCoordinatorPlayCommand`](avdelegatingplaybackcoordinatorplaycommand.md) — A command that indicates to play at a specific rate and time.
- [`AVDelegatingPlaybackCoordinatorPauseCommand`](avdelegatingplaybackcoordinatorpausecommand.md) — A command that indicates to pause playback.
- [`AVDelegatingPlaybackCoordinatorSeekCommand`](avdelegatingplaybackcoordinatorseekcommand.md) — A command that indicates to seek to a new time in the item timeline.
- [`AVDelegatingPlaybackCoordinatorBufferingCommand`](avdelegatingplaybackcoordinatorbufferingcommand.md) — A command that indicates to start buffering data in preparation for playback.

## Relationships

### Inherits From

- [`AVPlaybackCoordinator`](avplaybackcoordinator.md) — An object that coordinates the playback of players in a connected group.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### SharePlay

- [Destination Video](../visionos/destination-video.md) — Leverage SwiftUI to build an immersive media experience in a multiplatform app.
- [Supporting coordinated media playback](supporting-coordinated-media-playback.md) — Create synchronized media experiences that enable users to watch and listen across devices.
- [`AVPlaybackCoordinator`](avplaybackcoordinator.md) — An object that coordinates the playback of players in a connected group.
- [`AVPlayerPlaybackCoordinator`](avplayerplaybackcoordinator.md) — A playback coordinator subclass that coordinates the playback of player objects in a connected group.
- [`AVPlaybackCoordinationMedium`](avplaybackcoordinationmedium.md) — The AVPlaybackCoordinationMedium passes states and messages between its connected playback coordinators.
