---
title: "url"
path: /documentation/avfaudio/avaudioplayer/url
url: https://developer.apple.com/documentation/avfaudio/avaudioplayer/url
kind: property
module: AVFAudio
platforms: "iOS 2.2+, iPadOS 2.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# url

*Instance Property*

The URL of the audio file.

**Availability:** iOS 2.2+, iPadOS 2.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
var url: URL? { get }
```

## Discussion

This property is [`nil`](../../objectivec/nil-227m0.md) if you don’t create the player with a URL.

## See Also

### Inspecting the audio data

- [`data`](data.md) — The audio data associated with the player.
- [`format`](format.md) — The format of the player’s audio data.
- [`settings`](settings.md) — A dictionary that provides information about the player’s audio data.
