---
title: "audioFallback"
path: /documentation/avfoundation/avassettrack/associationtype/audiofallback
url: https://developer.apple.com/documentation/avfoundation/avassettrack/associationtype/audiofallback
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# audioFallback

*Type Property*

The track contains the same content as another track, but in a more widely supported format.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
static let audioFallback: AVAssetTrack.AssociationType
```

## Discussion

A player that doesn’t support the format of the original track can use the fallback track instead. For example, an asset may contain both stereo and a 5.1-channel audio tracks. In this case, marking the stereo track as the fallback for the 5.1-channel track ensures that devices not capable of playing 5.1-channel audio can still play an equivalent track.

## See Also

### Track association types

- [`chapterList`](chapterlist.md) — The associated track contains chapter information for the base track.
- [`forcedSubtitlesOnly`](forcedsubtitlesonly.md) — An association between a subtitle track containing forced and nonforced subtitles and one with a subtitle track containing only forced subtitles.
- [`metadataReferent`](metadatareferent.md) — An association between a metadata track and the track that it describes or annotates.
- [`selectionFollower`](selectionfollower.md) — An association between two tracks that specifies when a user selects the main track, the system should follow that selection by automatically selecting the associated track.
- [`timecode`](timecode.md) — An association between a timecode track providing timing information for the main track.
- [`renderMetadataSource`](rendermetadatasource.md) — Indicates an association between a metadata track and another track where the metadata provides additional information for rendering of that track.
