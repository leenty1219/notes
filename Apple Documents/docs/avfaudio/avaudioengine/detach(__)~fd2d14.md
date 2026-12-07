---
title: "detach(_:)"
path: /documentation/avfaudio/avaudioengine/detach(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudioengine/detach(_:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# detach(_:)

*Instance Method*

Detaches an audio node from the audio engine.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func detach(_ node: AVAudioNode)
```

## Parameters

- `node`: The audio node to detach.

## Discussion

If necessary, the audio engine safely disconnects the audio node before detaching it.

## See Also

### Attaching and detaching audio nodes

- [`attach(_:)`](attach(__)~c9002a.md) — Attaches an audio node to the audio engine.
- [`attachedNodes`](attachednodes.md) — A read-only set that contains the nodes you attach to the audio engine.
