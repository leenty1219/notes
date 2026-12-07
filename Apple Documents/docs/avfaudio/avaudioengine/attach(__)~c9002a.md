---
title: "attach(_:)"
path: /documentation/avfaudio/avaudioengine/attach(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudioengine/attach(_:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# attach(_:)

*Instance Method*

Attaches an audio node to the audio engine.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func attach(_ node: AVAudioNode)
```

## Parameters

- `node`: The audio node to attach.

## Discussion

An instance of [`AVAudioNode`](../avaudionode.md) isn’t usable until you attach it to the audio engine using this method.

```swift
// Create a player node that's used for audio playback.
let playerNode = AVAudioPlayerNode()

// Attach the player node to the engine.
engine.attach(playerNode)
```

## See Also

### Attaching and detaching audio nodes

- [`detach(_:)`](detach(__)~fd2d14.md) — Detaches an audio node from the audio engine.
- [`attachedNodes`](attachednodes.md) — A read-only set that contains the nodes you attach to the audio engine.
