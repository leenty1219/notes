---
title: "AVPlayerPlaybackCoordinatorDelegate"
path: /documentation/avfoundation/avplayerplaybackcoordinatordelegate
url: https://developer.apple.com/documentation/avfoundation/avplayerplaybackcoordinatordelegate
kind: protocol
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# AVPlayerPlaybackCoordinatorDelegate

*Protocol*

A protocol that defines the methods to implement to participate in playback coordination.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
protocol AVPlayerPlaybackCoordinatorDelegate : NSObjectProtocol, Sendable
```

## Topics

### Identifying items

- [`playbackCoordinator(_:identifierFor:)`](avplayerplaybackcoordinatordelegate/playbackcoordinator(__identifierfor_)~bd8fd3.md) — Returns an identifier for a player item.

### Retrieving interstitial time ranges

- [`playbackCoordinator(_:interstitialTimeRangesFor:)`](avplayerplaybackcoordinatordelegate/playbackcoordinator(__interstitialtimerangesfor_)~76e07d.md) — Asks the delegate for time ranges in a player item that don’t correspond to the primary content.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring the delegate

- [`delegate`](avplayerplaybackcoordinator/delegate.md) — A delegate object for the playback coordinator.
