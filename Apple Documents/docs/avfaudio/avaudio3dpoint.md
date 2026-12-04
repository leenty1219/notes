---
title: "AVAudio3DPoint"
path: /documentation/avfaudio/avaudio3dpoint
url: https://developer.apple.com/documentation/avfaudio/avaudio3dpoint
kind: struct
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudio3DPoint

*Structure*

A structure that represents a point in 3D space.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVAudio3DPoint
```

## Overview

Classes that deal with 3D audio, such as those adopting [`AVAudioMixing`](avaudiomixing.md) and [`AVAudioEnvironmentNode`](avaudioenvironmentnode.md), use this structure. The system represents this point in meters.

## Topics

### Creating a point

- [`init()`](avaudio3dpoint/init().md) — Creates a 3D point.
- [`init(x:y:z:)`](avaudio3dpoint/init(x_y_z_)~aa86f1.md) — Creates a 3D point using the x, y, and z coordinates you specify.
- [`AVAudioMake3DPoint(_:_:_:)`](avaudiomake3dpoint(______)~7f54a9.md) — Creates a 3D point using the x, y, and z coordinates you specify.

### Getting point properties

- [`x`](avaudio3dpoint/x.md) — The location on the x-axis, in meters.
- [`y`](avaudio3dpoint/y.md) — The location on the y-axis, in meters.
- [`z`](avaudio3dpoint/z.md) — The location on the z-axis, in meters.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Positions and orientations

- [`AVAudio3DVector`](avaudio3dvector.md) — A structure that represents a vector in 3D space, in degrees.
- [`AVAudio3DVectorOrientation`](avaudio3dvectororientation.md) — A structure that represents two orthogonal vectors that describe the orientation of the listener in 3D space.
- [`AVAudio3DAngularOrientation`](avaudio3dangularorientation.md) — A structure that represents the angular orientation of the listener in 3D space.
