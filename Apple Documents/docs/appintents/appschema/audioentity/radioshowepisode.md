---
title: "radioShowEpisode"
path: /documentation/appintents/appschema/audioentity/radioshowepisode
url: https://developer.apple.com/documentation/appintents/appschema/audioentity/radioshowepisode
kind: property
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# radioShowEpisode

*Instance Property*

An entity schema for a radio show episode.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
var radioShowEpisode: some AppSchemaEntity { get }
```

## Discussion

To make your app’s content available to Apple Intelligence, conform your [`AppEntity`](../../appentity.md) to a schema that describes your content to the system. If your app’s functionality aligns with the `audio` domain and its content matches the `radioShowEpisode` schema, you can generate the properties and protocol conformance the schema requires for your app entity implementation with the `@AppEntity( .audio.radioShowEpisode)` Swift macro. To make your app work with Siri, see [Apple Intelligence and Siri AI](../../apple-intelligence-and-siri-ai.md).

The following example shows an app entity that conforms to the `radioShowEpisode` schema:

```swift
@AppEntity(schema: .audio.radioShowEpisode)
struct RadioShowEpisodeEntity {
    // MARK: Static

    static let defaultQuery = RadioShowEpisodeEntityQuery()

    // MARK: Properties

    let id: <#Identifiable.ID#>

    var title: String
    var showName: String?
    var releaseDate: Date?
    var show: <#RadioShowEntity#>?

    var displayRepresentation: DisplayRepresentation {
        <#DisplayRepresentation#>
    }

    // MARK: Query

    struct RadioShowEpisodeEntityQuery: EntityQuery {
        func entities(for identifiers: [RadioShowEpisodeEntity.ID]) async throws -> [RadioShowEpisodeEntity] {
            <#code#>
        }
    }
}
```

The schema supports the following system experiences:

- Siri
- Shortcuts

For more information about the App Intents framework and the experiences it supports, see [Getting started with the App Intents framework](../../getting-started-with-the-app-intents-framework.md).

## See Also

### Content and parameter types

- [`album`](album.md) — An entity schema for an album.
- [`algorithmicRadioStation`](algorithmicradiostation.md) — An entity schema for an algorithmic radio station.
- [`ambientSound`](ambientsound.md) — An entity schema for an ambient sound.
- [`artist`](artist.md) — An entity schema for an artist.
- [`audiobook`](audiobook.md) — An entity schema for an audiobook.
- [`classicalMusicRecording`](classicalmusicrecording.md) — An entity schema for a classical music recording.
- [`liveRadioStation`](liveradiostation.md) — An entity schema for a live radio station.
- [`newsBrief`](newsbrief.md) — An entity schema for  news brief.
- [`newsProvider`](newsprovider.md) — An entity schema for  news provider.
- [`playlist`](playlist.md) — An entity schema for a playlist.
- [`podcastCollection`](podcastcollection.md) — An entity schema for a podcast collection.
- [`podcastEpisode`](podcastepisode.md) — An entity schema for a podcast episode.
- [`podcastShow`](podcastshow.md) — An entity schema for a podcast show.
- [`radioShow`](radioshow.md) — An entity schema for a radio show.
- [`song`](song.md) — An entity schema for a song.
