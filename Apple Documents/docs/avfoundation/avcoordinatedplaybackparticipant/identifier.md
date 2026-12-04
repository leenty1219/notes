---
title: "identifier"
path: /documentation/avfoundation/avcoordinatedplaybackparticipant/identifier
url: https://developer.apple.com/documentation/avfoundation/avcoordinatedplaybackparticipant/identifier
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# identifier

*Instance Property*

A unique identifier for the participant.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
var identifier: UUID { get }
```

## See Also

### Accessing participant status

- [`isReadyToPlay`](isreadytoplay.md) — A Boolean value that indicates whether the participant is ready to start coordinated playback.
- [`suspensionReasons`](suspensionreasons.md) — The reasons a participant isn’t currently participating in coordinated playback.
