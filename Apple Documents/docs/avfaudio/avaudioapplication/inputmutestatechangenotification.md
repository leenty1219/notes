---
title: "inputMuteStateChangeNotification"
path: /documentation/avfaudio/avaudioapplication/inputmutestatechangenotification
url: https://developer.apple.com/documentation/avfaudio/avaudioapplication/inputmutestatechangenotification
kind: property
module: AVFAudio
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 26.0+, watchOS 10.0+"
---

# inputMuteStateChangeNotification

*Type Property*

A notification the system posts when the app’s audio input mute state changes.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 26.0+, watchOS 10.0+

```swift
class let inputMuteStateChangeNotification: NSNotification.Name
```

## Topics

### User information keys

- [`muteStateKey`](mutestatekey.md) — A user information key to determine the app’s audio mute state.

## See Also

### Managing audio input mute state

- [`isInputMuted`](isinputmuted.md) — A Boolean value that indicates whether the app’s audio input is in a muted state.
- [`setInputMuted(_:)`](setinputmuted(__)~8d5222.md) — Sets a Boolean value that indicates whether the app’s audio input is in a muted state.
- [`setInputMuteStateChangeHandler(_:)`](setinputmutestatechangehandler(__)~89a614.md) — Sets a callback to handle changes to application-level audio muting states.
