---
title: "recordPermission"
path: /documentation/avfaudio/avaudioapplication/recordpermission-swift.property
url: https://developer.apple.com/documentation/avfaudio/avaudioapplication/recordpermission-swift.property
kind: property
module: AVFAudio
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# recordPermission

*Instance Property*

The app’s permission to record audio.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
var recordPermission: AVAudioApplication.recordPermission { get }
```

## Discussion

See [`requestRecordPermission(completionHandler:)`](requestrecordpermission(completionhandler_)~489c69.md) for more information.

## See Also

### Requesting audio recording permission

- [`requestRecordPermission(completionHandler:)`](requestrecordpermission(completionhandler_)~489c69.md) — Determines whether the app has permission to record audio.
- [`AVAudioApplication.recordPermission`](recordpermission-swift.enum.md) — Constants that indicate the app’s permission to record audio.
