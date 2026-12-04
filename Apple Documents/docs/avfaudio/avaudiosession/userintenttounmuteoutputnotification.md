---
title: "userIntentToUnmuteOutputNotification"
path: /documentation/avfaudio/avaudiosession/userintenttounmuteoutputnotification
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/userintenttounmuteoutputnotification
kind: property
module: AVFAudio
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# userIntentToUnmuteOutputNotification

*Type Property*

Notification sent to registered listeners when the application’s output is muted and user hints to unmute.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
class let userIntentToUnmuteOutputNotification: NSNotification.Name
```

## See Also

### Configuring audio muting

- [`isOutputMuted`](isoutputmuted.md) — A Boolean value that indicates whether audio output is in a muted state.
- [`setOutputMuted(_:)`](setoutputmuted(__)~ca8df4.md) — Sets a Boolean value to inform the system to mute the session’s output audio. The default value is false (unmuted).
- [`outputMuteStateChangeNotification`](outputmutestatechangenotification.md) — Notification sent to registered listeners when session’s output mute state changes.
- [`muteStateKey`](mutestatekey.md) — Keys for [`outputMuteStateChangeNotification`](outputmutestatechangenotification.md) Value is `NSNumber` type with boolean value 0 for unmuted or value 1 for muted (samples zeroed out)
- [`muteStateKey`](mutestatekey.md) — Keys for [`outputMuteStateChangeNotification`](outputmutestatechangenotification.md) Value is `NSNumber` type with boolean value 0 for unmuted or value 1 for muted (samples zeroed out)
