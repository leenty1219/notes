---
title: "AVAudioMake3DVector(_:_:_:)"
path: /documentation/avfaudio/avaudiomake3dvector(_:_:_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiomake3dvector(_:_:_:)
kind: func
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudioMake3DVector(_:_:_:)

*Function*

Creates a vector in 3D space, in degrees.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func AVAudioMake3DVector(_ x: Float, _ y: Float, _ z: Float) -> AVAudio3DVector
```

## Parameters

- `x`: The x position of the vector.
- `y`: The y position of the vector.
- `z`: The z position of the vector.

## Return Value

A new [`AVAudio3DVector`](avaudio3dvector.md) instance.
