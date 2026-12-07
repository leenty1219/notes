---
title: "selectionFollower"
path: /documentation/avfoundation/avassettrack/associationtype/selectionfollower
url: https://developer.apple.com/documentation/avfoundation/avassettrack/associationtype/selectionfollower
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# selectionFollower

*Type Property*

An association between two tracks that specifies when a user selects the main track, the system should follow that selection by automatically selecting the associated track.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
static let selectionFollower: AVAssetTrack.AssociationType
```

## Discussion

For example, a follower of an audio track could be a subtitle track in the same language. When the user chooses a language for audio, the subtitle language “follows” the audio language selection.

## See Also

### Track association types

- [`audioFallback`](audiofallback.md) — The track contains the same content as another track, but in a more widely supported format.
- [`chapterList`](chapterlist.md) — The associated track contains chapter information for the base track.
- [`forcedSubtitlesOnly`](forcedsubtitlesonly.md) — An association between a subtitle track containing forced and nonforced subtitles and one with a subtitle track containing only forced subtitles.
- [`metadataReferent`](metadatareferent.md) — An association between a metadata track and the track that it describes or annotates.
- [`timecode`](timecode.md) — An association between a timecode track providing timing information for the main track.
- [`renderMetadataSource`](rendermetadatasource.md) — Indicates an association between a metadata track and another track where the metadata provides additional information for rendering of that track.
