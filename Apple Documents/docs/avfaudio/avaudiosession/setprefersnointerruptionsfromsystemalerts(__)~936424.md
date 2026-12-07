---
title: "setPrefersNoInterruptionsFromSystemAlerts(_:)"
path: /documentation/avfaudio/avaudiosession/setprefersnointerruptionsfromsystemalerts(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/setprefersnointerruptionsfromsystemalerts(_:)
kind: method
module: AVFAudio
platforms: "iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, tvOS 14.5+, visionOS 1.0+, watchOS 7.3+"
---

# setPrefersNoInterruptionsFromSystemAlerts(_:)

*Instance Method*

Sets the preference for not interrupting the audio session with system alerts.

**Availability:** iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, tvOS 14.5+, visionOS 1.0+, watchOS 7.3+

```swift
func setPrefersNoInterruptionsFromSystemAlerts(_ inValue: Bool) throws
```

## Parameters

- `inValue`: The interruption preference value.

## Mentioned in

- [Handling audio interruptions](../handling-audio-interruptions.md)

## Discussion

Beginning in iOS 14, users can set a global preference that indicates whether the system displays incoming calls using a banner or a full-screen display style. If using the banner style, setting this value to [`true`](../../swift/true.md) prevents the system from interrupting the audio session with incoming call notifications, and gives the user an opportunity to accept or decline the call. The system only interrupts the audio session if the user accepts the call.

Enabling this preference can improve the user experience of apps with audio sessions that you don’t want to interrupt, such as those that record audiovisual media or that you use for music performance.

> **Important**
>
>  This preference has no effect if the device uses the full-screen display style—the system interrupts the audio session on incoming calls.

## See Also

### Handling interruptions

- [`prefersNoInterruptionsFromSystemAlerts`](prefersnointerruptionsfromsystemalerts.md) — A Boolean value that indicates a preference for not interrupting the session with system alerts.
- [`prefersInterruptionOnRouteDisconnect`](prefersinterruptiononroutedisconnect.md) — A Boolean value that indicates whether the system interrupts the audio session when the active route disconnects.
- [`setPrefersInterruptionOnRouteDisconnect(_:)`](setprefersinterruptiononroutedisconnect(__)~63931c.md) — Sets a preference to interrupt the audio session when the active route disconnects.
- [`interruptionNotification`](interruptionnotification.md) — A notification the system posts when an audio interruption occurs.
