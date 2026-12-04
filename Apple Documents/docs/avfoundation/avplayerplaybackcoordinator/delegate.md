---
title: "delegate"
path: /documentation/avfoundation/avplayerplaybackcoordinator/delegate
url: https://developer.apple.com/documentation/avfoundation/avplayerplaybackcoordinator/delegate
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# delegate

*Instance Property*

A delegate object for the playback coordinator.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
weak var delegate: (any AVPlayerPlaybackCoordinatorDelegate)? { get set }
```

## See Also

### Configuring the delegate

- [`AVPlayerPlaybackCoordinatorDelegate`](../avplayerplaybackcoordinatordelegate.md) — A protocol that defines the methods to implement to participate in playback coordination.
