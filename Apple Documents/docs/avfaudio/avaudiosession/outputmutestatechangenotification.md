---
title: "outputMuteStateChangeNotification"
path: /documentation/avfaudio/avaudiosession/outputmutestatechangenotification
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/outputmutestatechangenotification
kind: property
module: AVFAudio
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# outputMuteStateChangeNotification

*Type Property*

Notification sent to registered listeners when session’s output mute state changes.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
class let outputMuteStateChangeNotification: NSNotification.Name
```

## Discussion

The userInfo dictionary will contain the updated output mute value as accessed by [`muteStateKey`](mutestatekey.md)

## See Also

### Configuring audio muting

- [`isOutputMuted`](isoutputmuted.md) — A Boolean value that indicates whether audio output is in a muted state.
- [`setOutputMuted(_:)`](setoutputmuted(__)~ca8df4.md) — Sets a Boolean value to inform the system to mute the session’s output audio. The default value is false (unmuted).
- [`muteStateKey`](mutestatekey.md) — Keys for [`outputMuteStateChangeNotification`](outputmutestatechangenotification.md) Value is `NSNumber` type with boolean value 0 for unmuted or value 1 for muted (samples zeroed out)
- [`userIntentToUnmuteOutputNotification`](userintenttounmuteoutputnotification.md) — Notification sent to registered listeners when the application’s output is muted and user hints to unmute.
- [`userIntentToUnmuteOutputNotification`](userintenttounmuteoutputnotification.md) — Notification sent to registered listeners when the application’s output is muted and user hints to unmute.
- [`muteStateKey`](mutestatekey.md) — Keys for [`outputMuteStateChangeNotification`](outputmutestatechangenotification.md) Value is `NSNumber` type with boolean value 0 for unmuted or value 1 for muted (samples zeroed out)
