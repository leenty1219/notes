---
title: "hostTime(forBeats:error:)"
path: /documentation/avfaudio/avaudiosequencer/hosttime(forbeats:error:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosequencer/hosttime(forbeats:error:)
kind: method
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# hostTime(forBeats:error:)

*Instance Method*

Gets the host time the sequence plays at the specified position.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
func hostTime(forBeats inBeats: AVMusicTimeStamp, error outError: NSErrorPointer) -> UInt64
```

## Parameters

- `inBeats`: The timestamp for the beat position.
- `outError`: On exit, if an error occurs, a description of the error.

## Discussion

This call is valid when the player is in a playing state. It returns `0` with an error, otherwise, or if the starting position of the player is after the specified beat. The method uses the sequence’s tempo map to translate a beat time from the starting time and the beat of the player.

## See Also

### Managing time stamps

- [`AVMusicTimeStamp`](../avmusictimestamp.md) — A fractional number of beats.
- [`seconds(forBeats:)`](seconds(forbeats_)~0267e3.md) — Gets the time for the specified beat position (timestamp) in the track, in seconds.
