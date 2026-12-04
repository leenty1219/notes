---
title: "setPrefersInterruptionOnRouteDisconnect(_:)"
path: /documentation/avfaudio/avaudiosession/setprefersinterruptiononroutedisconnect(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/setprefersinterruptiononroutedisconnect(_:)
kind: method
module: AVFAudio
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# setPrefersInterruptionOnRouteDisconnect(_:)

*Instance Method*

Sets a preference to interrupt the audio session when the active route disconnects.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
func setPrefersInterruptionOnRouteDisconnect(_ inValue: Bool) throws
```

## Parameters

- `inValue`: Specify a [`false`](../../swift/false.md) value to opt out of interruption on route disconnect. Set to [`true`](../../swift/true.md) to reset to the default behavior.

## Discussion

The expected behavior of an app is to pause playback if a route change occurs due to a device no longer being available ([`AVAudioSession.RouteChangeReason.oldDeviceUnavailable`](routechangereason/olddeviceunavailable.md)). Starting in iOS 17, the system interrupts active Now Playing sessions when a route change occurs due to a disconnection event, but doesn’t interrupt other sessions.

## See Also

### Handling interruptions

- [`prefersNoInterruptionsFromSystemAlerts`](prefersnointerruptionsfromsystemalerts.md) — A Boolean value that indicates a preference for not interrupting the session with system alerts.
- [`setPrefersNoInterruptionsFromSystemAlerts(_:)`](setprefersnointerruptionsfromsystemalerts(__)~936424.md) — Sets the preference for not interrupting the audio session with system alerts.
- [`prefersInterruptionOnRouteDisconnect`](prefersinterruptiononroutedisconnect.md) — A Boolean value that indicates whether the system interrupts the audio session when the active route disconnects.
- [`interruptionNotification`](interruptionnotification.md) — A notification the system posts when an audio interruption occurs.
