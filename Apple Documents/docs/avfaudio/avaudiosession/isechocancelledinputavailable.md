---
title: "isEchoCancelledInputAvailable"
path: /documentation/avfaudio/avaudiosession/isechocancelledinputavailable
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/isechocancelledinputavailable
kind: property
module: AVFAudio
platforms: "iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, visionOS 2.2+"
---

# isEchoCancelledInputAvailable

*Instance Property*

A Boolean value that indicates whether the built-in microphone and speaker route supports echo cancellation.

**Availability:** iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, visionOS 2.2+

```swift
var isEchoCancelledInputAvailable: Bool { get }
```

## Discussion

This value is `true` if the device supports echo cancellation and the app uses the [`playAndRecord`](category-swift.struct/playandrecord.md) category and [`default`](mode-swift.struct/default.md) mode.

## See Also

### Configuring echo cancellation

- [`isEchoCancelledInputEnabled`](isechocancelledinputenabled.md) — A Boolean value that indicates whether an echo-canceled input is in an enabled state.
- [`setPrefersEchoCancelledInput(_:)`](setprefersechocancelledinput(__)~f9877e.md) — Sets a preference to enable echo-canceled input on supported hardware.
- [`prefersEchoCancelledInput`](prefersechocancelledinput.md) — A Boolean value that indicates the audio session’s preference for using an echo-canceled input.
