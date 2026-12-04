---
title: "muteStateKey"
path: /documentation/avfaudio/avaudioapplication/mutestatekey
url: https://developer.apple.com/documentation/avfaudio/avaudioapplication/mutestatekey
kind: property
module: AVFAudio
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 26.0+, watchOS 10.0+"
---

# muteStateKey

*Type Property*

A user information key to determine the app’s audio mute state.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 26.0+, watchOS 10.0+

```swift
class let muteStateKey: String
```

## Discussion

Use this key to retrieve the app’s mute state from an [`inputMuteStateChangeNotification`](inputmutestatechangenotification.md).
