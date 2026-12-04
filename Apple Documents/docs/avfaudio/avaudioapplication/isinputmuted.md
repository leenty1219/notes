---
title: "isInputMuted"
path: /documentation/avfaudio/avaudioapplication/isinputmuted
url: https://developer.apple.com/documentation/avfaudio/avaudioapplication/isinputmuted
kind: property
module: AVFAudio
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 26.0+, watchOS 10.0+"
---

# isInputMuted

*Instance Property*

A Boolean value that indicates whether the app’s audio input is in a muted state.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 26.0+, watchOS 10.0+

```swift
var isInputMuted: Bool { get }
```

## Discussion

Set a new value for this property by calling the [`setInputMuted(_:)`](setinputmuted(__)~8d5222.md) method.

## See Also

### Managing audio input mute state

- [`setInputMuted(_:)`](setinputmuted(__)~8d5222.md) — Sets a Boolean value that indicates whether the app’s audio input is in a muted state.
- [`inputMuteStateChangeNotification`](inputmutestatechangenotification.md) — A notification the system posts when the app’s audio input mute state changes.
- [`setInputMuteStateChangeHandler(_:)`](setinputmutestatechangehandler(__)~89a614.md) — Sets a callback to handle changes to application-level audio muting states.
