---
title: "speeds"
path: /documentation/avkit/avplayerviewcontroller/speeds
url: https://developer.apple.com/documentation/avkit/avplayerviewcontroller/speeds
kind: property
module: AVKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, tvOS 16.0+, visionOS 1.0+"
---

# speeds

*Instance Property*

A list of user-selectable playback speeds to show in the playback speed control.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, tvOS 16.0+, visionOS 1.0+

```swift
var speeds: [AVPlaybackSpeed] { get set }
```

## Discussion

By default, this property value equals [`systemDefaultSpeeds`](../avplaybackspeed/systemdefaultspeeds.md). Setting this property to an empty array hides the playback speed selection user interface.

To set the playback speed programmatically, call the [`selectSpeed(_:)`](selectspeed(__)~2b3b1f.md) method, or set the value of the [`defaultRate`](../../avfoundation/avplayer/defaultrate.md) property on the view controller’s associated player object.

## See Also

### Configuring playback speed

- [`selectedSpeed`](selectedspeed.md) — The currently selected playback speed.
- [`selectSpeed(_:)`](selectspeed(__)~2b3b1f.md) — Selects a specified playback speed.
- [`AVPlaybackSpeed`](../avplaybackspeed.md) — An object that represents a user-selectable playback speed in a playback user interface.
