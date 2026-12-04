---
title: "AVAudioSessionInterruptionFlags_ShouldResume"
path: /documentation/avfaudio/avaudiosessioninterruptionflags_shouldresume
url: https://developer.apple.com/documentation/avfaudio/avaudiosessioninterruptionflags_shouldresume
kind: var
module: AVFAudio
platforms: "iOS 4.0+ (deprecated 6.0), iPadOS 4.0+ (deprecated 6.0), Mac Catalyst 4.0+ (deprecated 6.0), visionOS 1.0+ (deprecated 1.0)"
---

# AVAudioSessionInterruptionFlags_ShouldResume

*Global Variable*

Indicates that your audio session is active and ready for use.

**Availability:** iOS 4.0+ (deprecated 6.0), iPadOS 4.0+ (deprecated 6.0), Mac Catalyst 4.0+ (deprecated 6.0), visionOS 1.0+ (deprecated 1.0)

```swift
var AVAudioSessionInterruptionFlags_ShouldResume: Int { get }
```

## Discussion

Your app can resume the interrupted audio operation. See [Handling audio interruptions](handling-audio-interruptions.md) for more information.
