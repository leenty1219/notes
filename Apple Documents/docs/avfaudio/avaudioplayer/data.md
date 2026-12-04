---
title: "data"
path: /documentation/avfaudio/avaudioplayer/data
url: https://developer.apple.com/documentation/avfaudio/avaudioplayer/data
kind: property
module: AVFAudio
platforms: "iOS 2.2+, iPadOS 2.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# data

*Instance Property*

The audio data associated with the player.

**Availability:** iOS 2.2+, iPadOS 2.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
var data: Data? { get }
```

## Discussion

This property is [`nil`](../../objectivec/nil-227m0.md) if you don’t create the player with a data buffer.

## See Also

### Inspecting the audio data

- [`url`](url.md) — The URL of the audio file.
- [`format`](format.md) — The format of the player’s audio data.
- [`settings`](settings.md) — A dictionary that provides information about the player’s audio data.
