---
title: "selectSpeed(_:)"
path: /documentation/avkit/avplayerviewcontroller/selectspeed(_:)
url: https://developer.apple.com/documentation/avkit/avplayerviewcontroller/selectspeed(_:)
kind: method
module: AVKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, tvOS 16.0+, visionOS 1.0+"
---

# selectSpeed(_:)

*Instance Method*

Selects a specified playback speed.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, tvOS 16.0+, visionOS 1.0+

```swift
func selectSpeed(_ speed: AVPlaybackSpeed)
```

## Parameters

- `speed`: The playback speed to select.

## Discussion

If you call this method with a speed that isn’t contained in the [`speeds`](speeds.md) property, the system ignores the call.

## See Also

### Configuring playback speed

- [`speeds`](speeds.md) — A list of user-selectable playback speeds to show in the playback speed control.
- [`selectedSpeed`](selectedspeed.md) — The currently selected playback speed.
- [`AVPlaybackSpeed`](../avplaybackspeed.md) — An object that represents a user-selectable playback speed in a playback user interface.
