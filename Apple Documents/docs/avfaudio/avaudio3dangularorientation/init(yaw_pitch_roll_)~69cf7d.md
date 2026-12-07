---
title: "init(yaw:pitch:roll:)"
path: /documentation/avfaudio/avaudio3dangularorientation/init(yaw:pitch:roll:)
url: https://developer.apple.com/documentation/avfaudio/avaudio3dangularorientation/init(yaw:pitch:roll:)
kind: init
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# init(yaw:pitch:roll:)

*Initializer*

Creates a 3D angular orientation using the yaw, pitch, and roll values you specify.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
init(yaw: Float, pitch: Float, roll: Float)
```

## Parameters

- `yaw`: The side-to-side movement of the listener’s head.
- `pitch`: The up-and-down movement of the listener’s head.
- `roll`: The tilt of the listener’s head.

## See Also

### Creating an angular orientation

- [`init()`](init().md) — Creates an angular orientation.
- [`AVAudioMake3DAngularOrientation(_:_:_:)`](../avaudiomake3dangularorientation(______)~0b2aa6.md) — Creates a 3D angular orientation using the yaw, pitch, and roll values you specify.
