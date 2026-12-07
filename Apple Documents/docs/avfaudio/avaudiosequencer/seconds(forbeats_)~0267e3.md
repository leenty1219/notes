---
title: "seconds(forBeats:)"
path: /documentation/avfaudio/avaudiosequencer/seconds(forbeats:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosequencer/seconds(forbeats:)
kind: method
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# seconds(forBeats:)

*Instance Method*

Gets the time for the specified beat position (timestamp) in the track, in seconds.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
func seconds(forBeats beats: AVMusicTimeStamp) -> TimeInterval
```

## Parameters

- `beats`: The timestamp for the beat position.

## See Also

### Managing time stamps

- [`AVMusicTimeStamp`](../avmusictimestamp.md) — A fractional number of beats.
- [`hostTime(forBeats:error:)`](hosttime(forbeats_error_)~d8be28.md) — Gets the host time the sequence plays at the specified position.
