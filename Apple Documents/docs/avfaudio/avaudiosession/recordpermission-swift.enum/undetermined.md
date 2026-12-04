---
title: "AVAudioSession.RecordPermission.undetermined"
path: /documentation/avfaudio/avaudiosession/recordpermission-swift.enum/undetermined
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/recordpermission-swift.enum/undetermined
kind: case
module: AVFAudio
platforms: "iOS 8.0+ (deprecated 17.0), iPadOS 8.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 4.0+ (deprecated 10.0)"
---

# AVAudioSession.RecordPermission.undetermined

*Case*

A value that indicates that the user hasn’t granted or denied recording permission.

**Availability:** iOS 8.0+ (deprecated 17.0), iPadOS 8.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 4.0+ (deprecated 10.0)

```swift
case undetermined
```

## Discussion

A permission of [`AVAudioSession.RecordPermission.undetermined`](undetermined.md) typically means that your app hasn’t requested, or is in the process of requesting, recording permission.

## See Also

### Checking record permissions

- [`AVAudioSession.RecordPermission.denied`](denied.md) — A value that indicates that the user has denied recording permission. *(deprecated)*
- [`AVAudioSession.RecordPermission.granted`](granted.md) — A value that indicates that the user has granted recording permission. *(deprecated)*
