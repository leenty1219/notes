---
title: "delegate"
path: /documentation/avfaudio/avaudioplayer/delegate
url: https://developer.apple.com/documentation/avfaudio/avaudioplayer/delegate
kind: property
module: AVFAudio
platforms: "iOS 2.2+, iPadOS 2.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# delegate

*Instance Property*

The delegate object for the audio player.

**Availability:** iOS 2.2+, iPadOS 2.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
weak var delegate: (any AVAudioPlayerDelegate)? { get set }
```

## See Also

### Responding to player events

- [`AVAudioPlayerDelegate`](../avaudioplayerdelegate.md) — A protocol that defines the methods to respond to audio playback events and decoding errors.
