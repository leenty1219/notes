---
title: "notifyOthersOnDeactivation"
path: /documentation/avfaudio/avaudiosession/setactiveoptions/notifyothersondeactivation
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/setactiveoptions/notifyothersondeactivation
kind: property
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# notifyOthersOnDeactivation

*Type Property*

An option that indicates that the system should notify other apps that you’ve deactivated your app’s audio session.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
static var notifyOthersOnDeactivation: AVAudioSession.SetActiveOptions { get }
```

## Discussion

When passed in the `options` parameter of the [`setActive(_:options:)`](../setactive(__options_)~858ed2.md) instance method, this option indicates that when your audio session deactivates, other audio sessions that had been interrupted by your session can return to their active state.

Only use this option when deactivating your audio session; that is, when you pass a value of [`false`](../../../swift/false.md) to the [`setActive(_:options:)`](../setactive(__options_)~858ed2.md) instance method.

## See Also

### Getting standard  options

- [`AVAudioSessionSetActiveFlags_NotifyOthersOnDeactivation`](../../avaudiosessionsetactiveflags_notifyothersondeactivation.md) — A flag that indicates that when your audio session deactivates, any audio sessions that your audio session interrupted can reactivate themselves. *(deprecated)*
