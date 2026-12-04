---
title: "AVPlayerPlaybackCoordinator"
path: /documentation/avfoundation/avplayerplaybackcoordinator
url: https://developer.apple.com/documentation/avfoundation/avplayerplaybackcoordinator
kind: class
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# AVPlayerPlaybackCoordinator

*Class*

A playback coordinator subclass that coordinates the playback of player objects in a connected group.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
class AVPlayerPlaybackCoordinator
```

## Overview

This object coordinates the state of [`AVPlayer`](avplayer.md) objects. You don’t create an instance of the coordinator, but instead access the player’s instance through its [`playbackCoordinator`](avplayer/playbackcoordinator.md) property.

Use the standard interfaces of [`AVPlayer`](avplayer.md) to control playback in your app. The coordinator automatically intercepts calls that affect transport control state, like [`setRate(_:time:atHostTime:)`](avplayer/setrate(__time_athosttime_)~012339.md), [`pause()`](avplayer/pause().md), and [`seek(to:completionHandler:)`](avplayer/seek(to_completionhandler_)-75bls~c820fb.md), and propagates them to other participants in the group when appropriate. Similarly, the coordinator observes rate and time changes from other participants and imposes them on the player. If this occurs, the player item posts notifications that identify the originating participant.

![A diagram representing two devices that each contain representations of the app, AVPlayer, AVPlayerItem, and AVPlayerPlaybackCoordinator relationships. The two AVPlayerPlaybackCoordinator items have a two-way dotted-line connection between the two devices.](https://developer.apple.com/images/com.apple.avfoundation/media-3839391@2x.png)

This object may automatically suspend coordinated playback when a system state change causes the player’s [`timeControlStatus`](avplayer/timecontrolstatus-swift.property.md) value to change from a playing state to a waiting or paused state. A suspension that begins because the player enters a waiting state due to an event like a network stall or interstitial playback, ends automatically when the player finishes waiting. However, if the system pauses playback due to a system state change, such as an audio session interruption, the suspension ends only after the player’s rate changes back to nonzero.

> **Important**
>
>  A playback coordinator doesn’t manage the playback queue of connected players. You need to implement custom logic to enqueue the same item across all connected players.

## Topics

### Accessing the player

- [`player`](avplayerplaybackcoordinator/player.md) — A player that participates in coordinated playback.

### Configuring the delegate

- [`delegate`](avplayerplaybackcoordinator/delegate.md) — A delegate object for the playback coordinator.
- [`AVPlayerPlaybackCoordinatorDelegate`](avplayerplaybackcoordinatordelegate.md) — A protocol that defines the methods to implement to participate in playback coordination.

### Managing coordination

- [`coordinate(using:)`](avplayerplaybackcoordinator/coordinate(using_)~68aa73.md) — Connects the playback coordinator to the coordination medium
- [`playbackCoordinationMedium`](avplayerplaybackcoordinator/playbackcoordinationmedium.md) — The AVPlaybackCoordinationMedium this playback coordinator is connected to.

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
- [`AVDelegatingPlaybackCoordinator`](avdelegatingplaybackcoordinator.md) — A playback coordinator subclass that coordinates the playback of custom player objects in a connected group.
- [`AVPlaybackCoordinationMedium`](avplaybackcoordinationmedium.md) — The AVPlaybackCoordinationMedium passes states and messages between its connected playback coordinators.
