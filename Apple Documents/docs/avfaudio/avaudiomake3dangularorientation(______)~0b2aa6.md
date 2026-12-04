---
title: "AVAudioMake3DAngularOrientation(_:_:_:)"
path: /documentation/avfaudio/avaudiomake3dangularorientation(_:_:_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiomake3dangularorientation(_:_:_:)
kind: func
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudioMake3DAngularOrientation(_:_:_:)

*Function*

Creates a 3D angular orientation using the yaw, pitch, and roll values you specify.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func AVAudioMake3DAngularOrientation(_ yaw: Float, _ pitch: Float, _ roll: Float) -> AVAudio3DAngularOrientation
```

## Parameters

- `yaw`: The side-to-side movement of the listener’s head.
- `pitch`: The up-and-down movement of the listener’s head.
- `roll`: The tilt of the listener’s head.

## Return Value

A new [`AVAudio3DAngularOrientation`](avaudio3dangularorientation.md) instance.

## See Also

### Creating an angular orientation

- [`init()`](avaudio3dangularorientation/init().md) — Creates an angular orientation.
- [`init(yaw:pitch:roll:)`](avaudio3dangularorientation/init(yaw_pitch_roll_)~69cf7d.md) — Creates a 3D angular orientation using the yaw, pitch, and roll values you specify.
