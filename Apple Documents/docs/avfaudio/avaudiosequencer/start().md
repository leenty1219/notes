---
title: "start()"
path: /documentation/avfaudio/avaudiosequencer/start()
url: https://developer.apple.com/documentation/avfaudio/avaudiosequencer/start()
kind: method
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# start()

*Instance Method*

Starts the sequencer’s player.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
func start() throws
```

## Discussion

If you don’t call [`prepareToPlay()`](preparetoplay().md), the framework calls it and then starts the player.

## See Also

### Operating an audio sequencer

- [`prepareToPlay()`](preparetoplay().md) — Gets ready to play the sequence by prerolling all events.
- [`stop()`](stop().md) — Stops the sequencer’s player.
