---
title: "AVAudio3DAngularOrientation"
path: /documentation/avfaudio/avaudio3dangularorientation
url: https://developer.apple.com/documentation/avfaudio/avaudio3dangularorientation
kind: struct
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudio3DAngularOrientation

*Structure*

A structure that represents the angular orientation of the listener in 3D space.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVAudio3DAngularOrientation
```

## Overview

This represents the three angles that describe the orientation of a listener’s head — yaw, pitch, and roll.

## Topics

### Creating an angular orientation

- [`init()`](avaudio3dangularorientation/init().md) — Creates an angular orientation.
- [`init(yaw:pitch:roll:)`](avaudio3dangularorientation/init(yaw_pitch_roll_)~69cf7d.md) — Creates a 3D angular orientation using the yaw, pitch, and roll values you specify.
- [`AVAudioMake3DAngularOrientation(_:_:_:)`](avaudiomake3dangularorientation(______)~0b2aa6.md) — Creates a 3D angular orientation using the yaw, pitch, and roll values you specify.

### Getting angular orientation properties

- [`yaw`](avaudio3dangularorientation/yaw.md) — The side-to-side movement of the listener’s head.
- [`pitch`](avaudio3dangularorientation/pitch.md) — The up-and-down movement of the listener’s head.
- [`roll`](avaudio3dangularorientation/roll.md) — The tilt of the listener’s head.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Positions and orientations

- [`AVAudio3DPoint`](avaudio3dpoint.md) — A structure that represents a point in 3D space.
- [`AVAudio3DVector`](avaudio3dvector.md) — A structure that represents a vector in 3D space, in degrees.
- [`AVAudio3DVectorOrientation`](avaudio3dvectororientation.md) — A structure that represents two orthogonal vectors that describe the orientation of the listener in 3D space.
