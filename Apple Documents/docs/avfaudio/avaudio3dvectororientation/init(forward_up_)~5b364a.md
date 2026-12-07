---
title: "init(forward:up:)"
path: /documentation/avfaudio/avaudio3dvectororientation/init(forward:up:)
url: https://developer.apple.com/documentation/avfaudio/avaudio3dvectororientation/init(forward:up:)
kind: init
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# init(forward:up:)

*Initializer*

Creates a 3D vector orientation instance using the forward and up vectors you specify.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
init(forward: AVAudio3DVector, up: AVAudio3DVector)
```

## Parameters

- `forward`: The forward vector points in the direction that the listener faces.
- `up`: The up vector is orthogonal to the forward vector and points upward from the listener’s head.

## See Also

### Creating a vector orientation

- [`init()`](init().md) — Creates a 3D vector orientation instance.
- [`AVAudioMake3DVectorOrientation(_:_:)`](../avaudiomake3dvectororientation(____)~e6969d.md) — Creates a 3D vector orientation instance using the forward and up vectors you specify.
