---
title: "AVAudio3DVector"
path: /documentation/avfaudio/avaudio3dvector
url: https://developer.apple.com/documentation/avfaudio/avaudio3dvector
kind: typealias
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudio3DVector

*Type Alias*

A structure that represents a vector in 3D space, in degrees.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias AVAudio3DVector = AVAudio3DPoint
```

## Discussion

Classes that deal with 3D audio use this structure, such as those that adopt the [`AVAudioMixing`](avaudiomixing.md) protocol and the [`AVAudioEnvironmentNode`](avaudioenvironmentnode.md) class.

## Topics

### Vector creation

- [`AVAudioMake3DVector(_:_:_:)`](avaudiomake3dvector(______)~4109fb.md) — Creates a vector in 3D space, in degrees.

## See Also

### Positions and orientations

- [`AVAudio3DPoint`](avaudio3dpoint.md) — A structure that represents a point in 3D space.
- [`AVAudio3DVectorOrientation`](avaudio3dvectororientation.md) — A structure that represents two orthogonal vectors that describe the orientation of the listener in 3D space.
- [`AVAudio3DAngularOrientation`](avaudio3dangularorientation.md) — A structure that represents the angular orientation of the listener in 3D space.
