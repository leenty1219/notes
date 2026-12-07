---
title: "AVPlaybackCoordinatorPlaybackControlDelegate"
path: /documentation/avfoundation/avplaybackcoordinatorplaybackcontroldelegate
url: https://developer.apple.com/documentation/avfoundation/avplaybackcoordinatorplaybackcontroldelegate
kind: protocol
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# AVPlaybackCoordinatorPlaybackControlDelegate

*Protocol*

A protocol that defines the method to implement to respond to playback commands from the playback coordinator.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
protocol AVPlaybackCoordinatorPlaybackControlDelegate : NSObjectProtocol, Sendable
```

## Topics

### Responding to commands

- [`playbackCoordinator(_:didIssue:completionHandler:)`](avplaybackcoordinatorplaybackcontroldelegate/playbackcoordinator(__didissue_completionhandler_)-73p3a~570c6c.md) — Tells the delegate to match the playback rate to that of the group when the rate is nonzero.
- [`playbackCoordinator(_:didIssue:completionHandler:)`](avplaybackcoordinatorplaybackcontroldelegate/playbackcoordinator(__didissue_completionhandler_)-56t01~80de26.md) — Tells the delegate to pause playback.
- [`playbackCoordinator(_:didIssue:completionHandler:)`](avplaybackcoordinatorplaybackcontroldelegate/playbackcoordinator(__didissue_completionhandler_)-4fk8y~0cffd8.md) — Tells the delegate to seek to a new time.
- [`playbackCoordinator(_:didIssue:completionHandler:)`](avplaybackcoordinatorplaybackcontroldelegate/playbackcoordinator(__didissue_completionhandler_)-btle~9dffa5.md) — Tells the delegate to expect playback soon and to start buffering media data in preparation.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a coordinator

- [`init(playbackControlDelegate:)`](avdelegatingplaybackcoordinator/init(playbackcontroldelegate_)~66910c.md) — Creates a playback coordinator for a custom playback object.
