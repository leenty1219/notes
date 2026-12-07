---
title: "attachedNodes"
path: /documentation/avfaudio/avaudioengine/attachednodes
url: https://developer.apple.com/documentation/avfaudio/avaudioengine/attachednodes
kind: property
module: AVFAudio
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# attachedNodes

*Instance Property*

A read-only set that contains the nodes you attach to the audio engine.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var attachedNodes: Set<AVAudioNode> { get }
```

## See Also

### Attaching and detaching audio nodes

- [`attach(_:)`](attach(__)~c9002a.md) — Attaches an audio node to the audio engine.
- [`detach(_:)`](detach(__)~fd2d14.md) — Detaches an audio node from the audio engine.
