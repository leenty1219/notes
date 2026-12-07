---
title: "externalMetadata"
path: /documentation/avfoundation/avplayeritem/externalmetadata
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/externalmetadata
kind: property
module: AVFoundation
platforms: "iOS 12.2+, iPadOS 12.2+, Mac Catalyst 13.1+, tvOS, visionOS 1.0+"
---

# externalMetadata

*Instance Property*

An array of additional metadata for the player item to supplement or replace an asset’s embedded metadata.

**Availability:** iOS 12.2+, iPadOS 12.2+, Mac Catalyst 13.1+, tvOS, visionOS 1.0+

```swift
var externalMetadata: [AVMetadataItem] { get set }
```

## Discussion

[`AVPlayerViewController`](../../avkit/avplayerviewcontroller.md) supports displaying the following metadata identifiers:

- [`commonKeyTitle`](../avmetadatakey/commonkeytitle.md)
- [`iTunesMetadataTrackSubTitle`](../avmetadataidentifier/itunesmetadatatracksubtitle.md)
- [`commonIdentifierArtwork`](../avmetadataidentifier/commonidentifierartwork.md)
- [`commonKeyDescription`](../avmetadatakey/commonkeydescription.md)
- [`iTunesMetadataKeyContentRating`](../avmetadatakey/itunesmetadatakeycontentrating.md)
- [`quickTimeMetadataKeyGenre`](../avmetadatakey/quicktimemetadatakeygenre.md)
