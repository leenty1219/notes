---
title: "prepareToPlay()"
path: /documentation/avfaudio/avaudiosequencer/preparetoplay()
url: https://developer.apple.com/documentation/avfaudio/avaudiosequencer/preparetoplay()
kind: method
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# prepareToPlay()

*Instance Method*

Gets ready to play the sequence by prerolling all events.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
func prepareToPlay()
```

## Discussion

The framework invokes this method automatically on play if you don’t call it, but it may delay startup.

## See Also

### Operating an audio sequencer

- [`start()`](start().md) — Starts the sequencer’s player.
- [`stop()`](stop().md) — Stops the sequencer’s player.
