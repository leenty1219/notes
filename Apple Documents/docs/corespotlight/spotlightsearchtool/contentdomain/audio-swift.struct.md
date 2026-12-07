---
title: "SpotlightSearchTool.ContentDomain.Audio"
path: /documentation/corespotlight/spotlightsearchtool/contentdomain/audio-swift.struct
url: https://developer.apple.com/documentation/corespotlight/spotlightsearchtool/contentdomain/audio-swift.struct
kind: struct
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# SpotlightSearchTool.ContentDomain.Audio

*Structure*

Attribute mapping for the audio domain.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
struct Audio
```

## Topics

### Configuring the domain

- [`init(artist:album:transcription:date:)`](audio-swift.struct/init(artist_album_transcription_date_)~83cc5c.md)

### Getting the domain attributes

- [`album`](audio-swift.struct/album.md) — Attributes queried for the album. Default: [`album`](../../searchableitemattribute/album.md)
- [`artist`](audio-swift.struct/artist.md) — Attributes queried for the artist. Default: [`artist`](../../searchableitemattribute/artist.md)
- [`date`](audio-swift.struct/date.md) — Attributes queried for the recording date. Default: [`contentCreationDate`](../../searchableitemattribute/contentcreationdate.md)
- [`transcription`](audio-swift.struct/transcription.md) — Attributes queried for transcribed text.

## Relationships

### Conforms To

- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the audio domain

- [`audio`](audio-swift.type.property.md) — Music, podcasts, voice memos, and other audio content.
- [`audio(_:)`](audio(__)~a604f5.md) — Music, podcasts, voice memos, and other audio content with custom attribute mapping.
