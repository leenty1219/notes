---
title: "init(audioSession:)"
path: /documentation/avkit/avinputpickerinteraction/init(audiosession:)
url: https://developer.apple.com/documentation/avkit/avinputpickerinteraction/init(audiosession:)
kind: init
module: AVKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# init(audioSession:)

*Initializer*

Creates a new instance of AVInputPickerInteraction using a specific `AVAudioSession`.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
init(audioSession: AVAudioSession?)
```

## Parameters

- `audioSession`: An optional recording configured audio session. If you provide a non-recording session, the input list will be empty.

## Discussion

Use this initializer when the provided `AVAudioSession` is in .record mode or you plan to switch it to record mode.

If nil session is passed in object will use a sharedInstance from `AVAudioSession`.

## See Also

### Creating an input picker

- [`init()`](init().md) — Creates a new instance of AVInputPickerController using a default sharedInstance from `AVAudioSession`.
