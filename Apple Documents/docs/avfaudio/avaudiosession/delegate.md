---
title: "delegate"
path: /documentation/avfaudio/avaudiosession/delegate
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/delegate
kind: property
module: AVFAudio
platforms: "Mac Catalyst 14.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0)"
---

# delegate

*Instance Property*

The delegate object for the audio session.

**Availability:** Mac Catalyst 14.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0)

```swift
unowned(unsafe) var delegate: (any AVAudioSessionDelegate)? { get set }
```

## Discussion

The delegate object must implement the protocol described in [`AVAudioSessionDelegate`](../avaudiosessiondelegate.md).

## See Also

### Responding to audio session changes

- [`AVAudioSessionDelegate`](../avaudiosessiondelegate.md) — A protocol that defines responses to changes in state for the audio session. *(deprecated)*
