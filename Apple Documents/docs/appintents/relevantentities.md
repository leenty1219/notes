---
title: "RelevantEntities"
path: /documentation/appintents/relevantentities
url: https://developer.apple.com/documentation/appintents/relevantentities
kind: struct
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# RelevantEntities

*Structure*

A type you use to donate your app’s songs, albums, artists, and other media items to play during workouts.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct RelevantEntities
```

## Mentioned in

- [Donating your app’s data and actions to the system](donating-your-apps-data-and-actions-to-the-system.md)

## Overview

Use the shared `RelevantEntities` object to donate songs, albums, artists, playlists, radio stations, podcasts, or other media-related content to the system. Base your donations on whatever criteria makes sense for your app. For example, you might donate songs that someone listens to frequently or donate new items that you think someone might like based on their tastes. The system uses your donations to offer suggestions for content someone can play during a workout or other scenario.

When you donate media items using this type, provide all the items at once using the [`updateEntities(_:for:)`](relevantentities/updateentities(__for_)~a797fd.md) method. Apps provide only one set of suggestions at a time, and those suggestions remain active until you clear them. Each time you call the [`updateEntities(_:for:)`](relevantentities/updateentities(__for_)~a797fd.md) method, the system replaces your app’s previous suggestions with the new set. If you don’t have any suggestions, you can specify an empty array when calling the method. If someone doesn’t launch your app, the system automatically expires your app’s suggestions after approximately four weeks.

## Topics

### Getting the shared type

- [`shared`](relevantentities/shared.md) — The shared instance of this class.

### Donating entities

- [`updateEntities(_:for:)`](relevantentities/updateentities(__for_)~a797fd.md) — Donates suggested entities for a single context.

### Removing the current donations

- [`removeAllEntities()`](relevantentities/removeallentities().md) — Removes all suggested entities across all contexts.
- [`removeAllEntities(for:)`](relevantentities/removeallentities(for_)~f585b6.md) — Removes all donated entities for the given context.
- [`removeEntities(_:)`](relevantentities/removeentities(__)~7c8f86.md) — Removes the specified entities across all contexts.
- [`removeEntities(_:from:)`](relevantentities/removeentities(__from_)~9674d2.md) — Removes specific entities from the given context.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Entity relevance

- [`AppEntityContext`](appentitycontext.md) — The context used to scope suggested entity donations to a specific domain.
- [`AudioContext`](audiocontext.md) — Specifies the type of audio activity to associate with a suggested entity, allowing the system to surface relevant suggestions at the right moment.
