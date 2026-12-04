---
title: "play(_:)"
path: /documentation/avkit/avcaptureevent/play(_:)
url: https://developer.apple.com/documentation/avkit/avcaptureevent/play(_:)
kind: method
module: AVKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# play(_:)

*Instance Method*

Plays the specified capture sound through AirPods.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
func play(_ sound: AVCaptureEventSound) -> Bool
```

## Parameters

- `sound`: The capture sound to play for this event.

## Return Value

A Boolean value that indicates whether the system played the sound.

## Discussion

This method has no effect if [`shouldPlaySound`](shouldplaysound.md) is `false` or if the event object’s lifetime exceeds 15 seconds.

> **Important**
>
> To use AirPods Camera Control, it must be available in your country or region. AirPods Camera Control is not currently available in the European Union.

## See Also

### Playing a sound

- [`shouldPlaySound`](shouldplaysound.md) — A Boolean value that indicates whether you must play a sound manually.
