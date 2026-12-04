---
title: "AVMakeBeatRange(_:_:)"
path: /documentation/avfaudio/avmakebeatrange(_:_:)
url: https://developer.apple.com/documentation/avfaudio/avmakebeatrange(_:_:)
kind: func
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVMakeBeatRange(_:_:)

*Function*

Creates a beat range with the specified start time and length.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func AVMakeBeatRange(_ startBeat: AVMusicTimeStamp, _ lengthInBeats: AVMusicTimeStamp) -> AVBeatRange
```

## Parameters

- `startBeat`: The timestamp for the start position.
- `lengthInBeats`: The length of the beat range, in beats.
