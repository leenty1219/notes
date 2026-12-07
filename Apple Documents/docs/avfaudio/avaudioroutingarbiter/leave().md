---
title: "leave()"
path: /documentation/avfaudio/avaudioroutingarbiter/leave()
url: https://developer.apple.com/documentation/avfaudio/avaudioroutingarbiter/leave()
kind: method
module: AVFAudio
platforms: "macOS 11.0+"
---

# leave()

*Instance Method*

Stops an app’s participation in audio routing arbitration.

**Availability:** macOS 11.0+

```swift
func leave()
```

## Discussion

Configure your app to notify the system when the app stops using audio for an undetermined duration. For example, for a Voice over IP (VoIP) app, call this method when the VoIP call ends. Calling this method allows the system to make an informed decision when multiple Apple devices are trying to take ownership of a Bluetooth audio route.

## See Also

### Joining AirPods automatic switching

- [`begin(category:completionHandler:)`](begin(category_completionhandler_)~226b0f.md) — Begins routing arbitration to take ownership of a nearby Bluetooth audio route.
- [`AVAudioRoutingArbiter.Category`](category.md) — Categories that describe the general nature of your app’s audio use.
