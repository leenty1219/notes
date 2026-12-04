---
title: "prefersEchoCancelledInput"
path: /documentation/avfaudio/avaudiosession/prefersechocancelledinput
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/prefersechocancelledinput
kind: property
module: AVFAudio
platforms: "iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+"
---

# prefersEchoCancelledInput

*Instance Property*

A Boolean value that indicates the audio session’s preference for using an echo-canceled input.

**Availability:** iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+

```swift
var prefersEchoCancelledInput: Bool { get }
```

## See Also

### Configuring echo cancellation

- [`isEchoCancelledInputAvailable`](isechocancelledinputavailable.md) — A Boolean value that indicates whether the built-in microphone and speaker route supports echo cancellation.
- [`isEchoCancelledInputEnabled`](isechocancelledinputenabled.md) — A Boolean value that indicates whether an echo-canceled input is in an enabled state.
- [`setPrefersEchoCancelledInput(_:)`](setprefersechocancelledinput(__)~f9877e.md) — Sets a preference to enable echo-canceled input on supported hardware.
