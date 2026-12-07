---
title: "recordPermission"
path: /documentation/avfaudio/avaudiosession/recordpermission-swift.property
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/recordpermission-swift.property
kind: property
module: AVFAudio
platforms: "iOS 8.0+ (deprecated 17.0), iPadOS 8.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 4.0+ (deprecated 10.0)"
---

# recordPermission

*Instance Property*

The current recording permission status.

**Availability:** iOS 8.0+ (deprecated 17.0), iPadOS 8.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 4.0+ (deprecated 10.0)

```swift
var recordPermission: AVAudioSession.RecordPermission { get }
```

## Return Value

Returns one of three status values:

## Discussion

- The user granted permission to record ([`AVAudioSession.RecordPermission.granted`](recordpermission-swift.enum/granted.md)).
- The user denied recording permission ([`AVAudioSession.RecordPermission.denied`](recordpermission-swift.enum/denied.md)).
- Recording permission hasn’t been requested ([`AVAudioSession.RecordPermission.undetermined`](recordpermission-swift.enum/undetermined.md)).

## Topics

### Permission states

- [`AVAudioSession.RecordPermission`](recordpermission-swift.enum.md) — The values that define the current state of the record permission request.

## See Also

### Requesting permission to record

- [`requestRecordPermission(_:)`](requestrecordpermission(__)~94d0ae.md) — Requests the user’s permission to record audio. *(deprecated)*
