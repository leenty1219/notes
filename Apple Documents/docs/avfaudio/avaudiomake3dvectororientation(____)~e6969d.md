---
title: "AVAudioMake3DVectorOrientation(_:_:)"
path: /documentation/avfaudio/avaudiomake3dvectororientation(_:_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiomake3dvectororientation(_:_:)
kind: func
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudioMake3DVectorOrientation(_:_:)

*Function*

Creates a 3D vector orientation instance using the forward and up vectors you specify.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func AVAudioMake3DVectorOrientation(_ forward: AVAudio3DVector, _ up: AVAudio3DVector) -> AVAudio3DVectorOrientation
```

## Parameters

- `forward`: The forward vector points in the direction that the listener faces.
- `up`: The up vector is orthogonal to the forward vector and points upward from the listener’s head.

## Return Value

A new [`AVAudioMake3DVectorOrientation(_:_:)`](avaudiomake3dvectororientation(____)~e6969d.md) object.

## See Also

### Creating a vector orientation

- [`init()`](avaudio3dvectororientation/init().md) — Creates a 3D vector orientation instance.
- [`init(forward:up:)`](avaudio3dvectororientation/init(forward_up_)~5b364a.md) — Creates a 3D vector orientation instance using the forward and up vectors you specify.
