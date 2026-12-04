---
title: "playlist"
path: /documentation/appintents/appschema/audioentity/playlist
url: https://developer.apple.com/documentation/appintents/appschema/audioentity/playlist
kind: property
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# playlist

*Instance Property*

An entity schema for a playlist.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
var playlist: some AppSchemaEntity { get }
```

## Discussion

To make your app’s content available to Apple Intelligence, conform your [`AppEntity`](../../appentity.md) to a schema that describes your content to the system. If your app’s functionality aligns with the `audio` domain and its content matches the `playlist` schema, you can generate the properties and protocol conformance the schema requires for your app entity implementation with the `@AppEntity( .audio.playlist)` Swift macro. To make your app work with Siri, see [Apple Intelligence and Siri AI](../../apple-intelligence-and-siri-ai.md).

The following example shows an app entity that conforms to the `playlist` schema:

```swift
@AppEntity(schema: .audio.playlist)
struct PlaylistEntity {
    // MARK: Static

    static let defaultQuery = PlaylistEntityQuery()

    // MARK: Properties

    let id: <#Identifiable.ID#>

    var title: String
    var owner: <#Owner#>?
    var createdByMe: Bool?
    var curatedForMe: Bool?

    var displayRepresentation: DisplayRepresentation {
        <#DisplayRepresentation#>
    }

    // MARK: Query

    struct PlaylistEntityQuery: EntityQuery {
        func entities(for identifiers: [PlaylistEntity.ID]) async throws -> [PlaylistEntity] {
            <#code#>
        }
    }
}
```

Define a `@UnionValue` enumeration for the `owner` property, as in the following example, by typing the first few characters of `audio_owner` in Xcode and selecting it from the code-completion suggestions.

```swift
@UnionValue
enum Owner {
    case person(IntentPerson)
    case name(String)
}
```

> **Tip**
>
> Keep the cases that your app supports and remove the rest.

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
- [`podcastCollection`](podcastcollection.md) — An entity schema for a podcast collection.
- [`podcastEpisode`](podcastepisode.md) — An entity schema for a podcast episode.
- [`podcastShow`](podcastshow.md) — An entity schema for a podcast show.
- [`radioShow`](radioshow.md) — An entity schema for a radio show.
- [`radioShowEpisode`](radioshowepisode.md) — An entity schema for a radio show episode.
- [`song`](song.md) — An entity schema for a song.
