---
title: "AVAudio3DVectorOrientation"
path: /documentation/avfaudio/avaudio3dvectororientation
url: https://developer.apple.com/documentation/avfaudio/avaudio3dvectororientation
kind: struct
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudio3DVectorOrientation

*Structure*

A structure that represents two orthogonal vectors that describe the orientation of the listener in 3D space.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVAudio3DVectorOrientation
```

## Overview

Two orthogonal vectors describe the orientation of the listener. The forward vector points in the direction the listener faces. The up vector is orthogonal to the forward vector and points upward from the listener’s head.

## Topics

### Creating a vector orientation

- [`init()`](avaudio3dvectororientation/init().md) — Creates a 3D vector orientation instance.
- [`init(forward:up:)`](avaudio3dvectororientation/init(forward_up_)~5b364a.md) — Creates a 3D vector orientation instance using the forward and up vectors you specify.
- [`AVAudioMake3DVectorOrientation(_:_:)`](avaudiomake3dvectororientation(____)~e6969d.md) — Creates a 3D vector orientation instance using the forward and up vectors you specify.

### Getting vector orientation properties

- [`forward`](avaudio3dvectororientation/forward.md) — The forward vector points in the direction that the listener faces.
- [`up`](avaudio3dvectororientation/up.md) — The up vector is orthogonal to the forward vector and points upward from the listener’s head.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Positions and orientations

- [`AVAudio3DPoint`](avaudio3dpoint.md) — A structure that represents a point in 3D space.
- [`AVAudio3DVector`](avaudio3dvector.md) — A structure that represents a vector in 3D space, in degrees.
- [`AVAudio3DAngularOrientation`](avaudio3dangularorientation.md) — A structure that represents the angular orientation of the listener in 3D space.
