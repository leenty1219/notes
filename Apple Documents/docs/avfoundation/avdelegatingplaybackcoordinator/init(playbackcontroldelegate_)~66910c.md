---
title: "init(playbackControlDelegate:)"
path: /documentation/avfoundation/avdelegatingplaybackcoordinator/init(playbackcontroldelegate:)
url: https://developer.apple.com/documentation/avfoundation/avdelegatingplaybackcoordinator/init(playbackcontroldelegate:)
kind: init
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# init(playbackControlDelegate:)

*Initializer*

Creates a playback coordinator for a custom playback object.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
init(playbackControlDelegate: any AVPlaybackCoordinatorPlaybackControlDelegate)
```

## Parameters

- `playbackControlDelegate`: The playback control delegate for the playback coordinator.

## Discussion

If your app doesn’t use [`AVPlayer`](../avplayer.md) for playback, create an instance of this class to coordinate playback of your customer player.

## See Also

### Creating a coordinator

- [`AVPlaybackCoordinatorPlaybackControlDelegate`](../avplaybackcoordinatorplaybackcontroldelegate.md) — A protocol that defines the method to implement to respond to playback commands from the playback coordinator.
