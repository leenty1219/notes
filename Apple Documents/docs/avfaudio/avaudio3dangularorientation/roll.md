---
title: "roll"
path: /documentation/avfaudio/avaudio3dangularorientation/roll
url: https://developer.apple.com/documentation/avfaudio/avaudio3dangularorientation/roll
kind: property
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# roll

*Instance Property*

The tilt of the listener’s head.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var roll: Float
```

## Discussion

The roll axis describes the tilt of the listener’s head, and is perpendicular to the other two axes. Its origin is at the center of the listener’s head and points toward the listener’s nose. A positive roll is to the right going from `0` to `180` degrees. A negative roll is to the left going from `0` to `-180` degrees.

## See Also

### Getting angular orientation properties

- [`yaw`](yaw.md) — The side-to-side movement of the listener’s head.
- [`pitch`](pitch.md) — The up-and-down movement of the listener’s head.
