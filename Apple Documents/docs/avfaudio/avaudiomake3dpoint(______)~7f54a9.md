---
title: "AVAudioMake3DPoint(_:_:_:)"
path: /documentation/avfaudio/avaudiomake3dpoint(_:_:_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiomake3dpoint(_:_:_:)
kind: func
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudioMake3DPoint(_:_:_:)

*Function*

Creates a 3D point using the x, y, and z coordinates you specify.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func AVAudioMake3DPoint(_ x: Float, _ y: Float, _ z: Float) -> AVAudio3DPoint
```

## Parameters

- `x`: The location on the x-axis, in meters.
- `y`: The location on the y-axis, in meters.
- `z`: The location on the z-axis, in meters.

## Return Value

A new [`AVAudio3DPoint`](avaudio3dpoint.md) instance.

## See Also

### Creating a point

- [`init()`](avaudio3dpoint/init().md) — Creates a 3D point.
- [`init(x:y:z:)`](avaudio3dpoint/init(x_y_z_)~aa86f1.md) — Creates a 3D point using the x, y, and z coordinates you specify.
