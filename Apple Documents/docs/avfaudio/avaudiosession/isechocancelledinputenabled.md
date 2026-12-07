---
title: "isEchoCancelledInputEnabled"
path: /documentation/avfaudio/avaudiosession/isechocancelledinputenabled
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/isechocancelledinputenabled
kind: property
module: AVFAudio
platforms: "iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+"
---

# isEchoCancelledInputEnabled

*Instance Property*

A Boolean value that indicates whether an echo-canceled input is in an enabled state.

**Availability:** iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+

```swift
var isEchoCancelledInputEnabled: Bool { get }
```

## Discussion

For more information about echo cancellation, see [`setPrefersEchoCancelledInput(_:)`](setprefersechocancelledinput(__)~f9877e.md).

## See Also

### Configuring echo cancellation

- [`isEchoCancelledInputAvailable`](isechocancelledinputavailable.md) — A Boolean value that indicates whether the built-in microphone and speaker route supports echo cancellation.
- [`setPrefersEchoCancelledInput(_:)`](setprefersechocancelledinput(__)~f9877e.md) — Sets a preference to enable echo-canceled input on supported hardware.
- [`prefersEchoCancelledInput`](prefersechocancelledinput.md) — A Boolean value that indicates the audio session’s preference for using an echo-canceled input.
