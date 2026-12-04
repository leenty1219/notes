---
title: "AVAudioSessionSetActiveFlags_NotifyOthersOnDeactivation"
path: /documentation/avfaudio/avaudiosessionsetactiveflags_notifyothersondeactivation
url: https://developer.apple.com/documentation/avfaudio/avaudiosessionsetactiveflags_notifyothersondeactivation
kind: var
module: AVFAudio
platforms: "iOS 4.0+ (deprecated 6.0), iPadOS 4.0+ (deprecated 6.0), Mac Catalyst 4.0+ (deprecated 6.0), visionOS 1.0+ (deprecated 1.0)"
---

# AVAudioSessionSetActiveFlags_NotifyOthersOnDeactivation

*Global Variable*

A flag that indicates that when your audio session deactivates, any audio sessions that your audio session interrupted can reactivate themselves.

**Availability:** iOS 4.0+ (deprecated 6.0), iPadOS 4.0+ (deprecated 6.0), Mac Catalyst 4.0+ (deprecated 6.0), visionOS 1.0+ (deprecated 1.0)

```swift
var AVAudioSessionSetActiveFlags_NotifyOthersOnDeactivation: Int { get }
```

## Discussion

This flag works when passed in the `flags` parameter of the [`setActive(_:withFlags:)`](avaudiosession/setactive(__withflags_)~81b54a.md) instance method. You use this flag only when deactivating your audio session.

## See Also

### Getting standard  options

- [`notifyOthersOnDeactivation`](avaudiosession/setactiveoptions/notifyothersondeactivation.md) — An option that indicates that the system should notify other apps that you’ve deactivated your app’s audio session.
