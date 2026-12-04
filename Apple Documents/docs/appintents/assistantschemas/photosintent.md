---
title: "AssistantSchemas.PhotosIntent"
path: /documentation/appintents/assistantschemas/photosintent
url: https://developer.apple.com/documentation/appintents/assistantschemas/photosintent
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AssistantSchemas.PhotosIntent

*Protocol*

Assistant schema conformance for app intents that offer photo and video functionality.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
protocol PhotosIntent : AssistantSchemas.Model
```

## Topics

### Instance Properties

- [`addAssetsToAlbum`](photosintent/addassetstoalbum.md) — The app intent conforms to the schema for adding an asset to an album. *(deprecated)*
- [`cleanupPhoto`](photosintent/cleanupphoto.md) — The app intent conforms to the schema for undoing edits to an asset. *(deprecated)*
- [`copyEdits`](photosintent/copyedits.md) — The app intent conforms to the schema for copying edits to an asset. *(deprecated)*
- [`createAlbum`](photosintent/createalbum.md) — The app intent conforms to the schema for creating an album. *(deprecated)*
- [`createAssets`](photosintent/createassets.md) — The app intent conforms to the schema for creating an asset. *(deprecated)*
- [`crop`](photosintent/crop.md) — The app intent conforms to the schema for cropping an asset. *(deprecated)*
- [`deleteAlbum`](photosintent/deletealbum.md) — The app intent conforms to the schema for deleting an album. *(deprecated)*
- [`deleteAssets`](photosintent/deleteassets.md) — The app intent conforms to the schema for deleting an asset. *(deprecated)*
- [`duplicateAssets`](photosintent/duplicateassets.md) — The app intent conforms to the schema for duplicating an asset. *(deprecated)*
- [`openAlbum`](photosintent/openalbum.md) — The app intent conforms to the schema for opening an album. *(deprecated)*
- [`openAsset`](photosintent/openasset.md) — The app intent conforms to the schema for opening an asset. *(deprecated)*
- [`pasteEdits`](photosintent/pasteedits.md) — The app intent conforms to the schema for pasting edits to an asset. *(deprecated)*
- [`postToSharedAlbum`](photosintent/posttosharedalbum.md) — The app intent conforms to the schema for posting an asset to a shared album. *(deprecated)*
- [`removeAssetsFromAlbum`](photosintent/removeassetsfromalbum.md) — The app intent conforms to the schema for removing an asset from an album. *(deprecated)*
- [`search`](photosintent/search.md) — The app intent conforms to the schema for searching the content in the media library. *(deprecated)*
- [`setDepth`](photosintent/setdepth.md) — The app intent conforms to the schema for setting the aperture of an asset. *(deprecated)*
- [`setExposure`](photosintent/setexposure.md) — The app intent conforms to the schema for setting the exposure of an asset. *(deprecated)*
- [`setFilter`](photosintent/setfilter.md) — The app intent conforms to the schema for applying a filter to an asset. *(deprecated)*
- [`setRotation`](photosintent/setrotation.md) — The app intent conforms to the schema for rotating an asset. *(deprecated)*
- [`setSaturation`](photosintent/setsaturation.md) — The app intent conforms to the schema for setting the saturation of an asset. *(deprecated)*
- [`setWarmth`](photosintent/setwarmth.md) — The app intent conforms to the schema for setting the warmth of an asset. *(deprecated)*
- [`straighten`](photosintent/straighten.md) — The app intent conforms to the schema for straightening an asset. *(deprecated)*
- [`toggleDepth`](photosintent/toggledepth.md) — The app intent conforms to the schema for toggling the depth of an asset. *(deprecated)*
- [`toggleSuggestedEdits`](photosintent/togglesuggestededits.md) — The app intent conforms to the schema for enhancing an asset. *(deprecated)*
- [`updateAlbum`](photosintent/updatealbum.md) — The app intent conforms to the schema for updating an album. *(deprecated)*
- [`updateAsset`](photosintent/updateasset.md) — The app intent conforms to the schema for updating an asset. *(deprecated)*
- [`updateRecognizedPerson`](photosintent/updaterecognizedperson.md) — The app intent conforms to the schema for updating a recognized person in an asset. *(deprecated)*

## Relationships

### Inherits From

- [`AssistantSchemas.Model`](model.md) *(deprecated)*

### Conforming Types

- [`AssistantSchema.IntentSchema`](../assistantschema/intentschema.md) *(deprecated)*
- [`AssistantSchemas.IntentSchema`](intentschema.md) *(deprecated)*
