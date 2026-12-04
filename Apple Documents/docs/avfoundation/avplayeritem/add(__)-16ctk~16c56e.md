---
title: "add(_:)"
path: /documentation/avfoundation/avplayeritem/add(_:)-16ctk
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/add(_:)-16ctk
kind: method
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# add(_:)

*Instance Method*

Adds the specified player item output object to the receiver.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
nonisolated func add(_ output: AVPlayerItemOutput)
```

## Parameters

- `output`: The player item output object to associate with the item.

## Discussion

When you add an [`AVPlayerItemOutput`](../avplayeritemoutput.md) object to an item, the samples associated with that output object are processed according to the rules for mixing, composing, or excluding content that the [`AVPlayer`](../avplayer.md) object honors for the specific media type. For example, video media is composed according to the instructions provided by the player item’s video composition object and audio media is mixed according to the parameters of its audio mix object.

## See Also

### Related Documentation

- [`audioMix`](audiomix.md) — The audio mix parameters to be applied during playback.
- [`videoComposition`](videocomposition.md) — The video composition settings to be applied during playback.

### Managing player item outputs

- [`outputs`](outputs.md) — An array of outputs associated with the player item.
- [`remove(_:)`](remove(__)-46b1r~ff9996.md) — Removes the specified player item output object from the receiver.
