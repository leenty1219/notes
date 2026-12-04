---
title: "AVAssetTrack.AssociationType"
path: /documentation/avfoundation/avassettrack/associationtype
url: https://developer.apple.com/documentation/avfoundation/avassettrack/associationtype
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAssetTrack.AssociationType

*Structure*

Constants that define track association types.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AssociationType
```

## Topics

### Track association types

- [`audioFallback`](associationtype/audiofallback.md) — The track contains the same content as another track, but in a more widely supported format.
- [`chapterList`](associationtype/chapterlist.md) — The associated track contains chapter information for the base track.
- [`forcedSubtitlesOnly`](associationtype/forcedsubtitlesonly.md) — An association between a subtitle track containing forced and nonforced subtitles and one with a subtitle track containing only forced subtitles.
- [`metadataReferent`](associationtype/metadatareferent.md) — An association between a metadata track and the track that it describes or annotates.
- [`selectionFollower`](associationtype/selectionfollower.md) — An association between two tracks that specifies when a user selects the main track, the system should follow that selection by automatically selecting the associated track.
- [`timecode`](associationtype/timecode.md) — An association between a timecode track providing timing information for the main track.
- [`renderMetadataSource`](associationtype/rendermetadatasource.md) — Indicates an association between a metadata track and another track where the metadata provides additional information for rendering of that track.

### Initializers

- [`init(rawValue:)`](associationtype/init(rawvalue_)~856649.md) — Creates an association type with a string value.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
