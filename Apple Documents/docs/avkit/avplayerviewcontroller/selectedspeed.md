---
title: "selectedSpeed"
path: /documentation/avkit/avplayerviewcontroller/selectedspeed
url: https://developer.apple.com/documentation/avkit/avplayerviewcontroller/selectedspeed
kind: property
module: AVKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, tvOS 16.0+, visionOS 1.0+"
---

# selectedSpeed

*Instance Property*

The currently selected playback speed.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, tvOS 16.0+, visionOS 1.0+

```swift
var selectedSpeed: AVPlaybackSpeed? { get }
```

## Discussion

This value reflects the associated player’s [`defaultRate`](../../avfoundation/avplayer/defaultrate.md) property value. If you set the [`defaultRate`](../../avfoundation/avplayer/defaultrate.md) to a value that doesn’t match a speed contained in the [`speeds`](speeds.md) property, the system sets this value to `nil`.

## See Also

### Configuring playback speed

- [`speeds`](speeds.md) — A list of user-selectable playback speeds to show in the playback speed control.
- [`selectSpeed(_:)`](selectspeed(__)~2b3b1f.md) — Selects a specified playback speed.
- [`AVPlaybackSpeed`](../avplaybackspeed.md) — An object that represents a user-selectable playback speed in a playback user interface.
