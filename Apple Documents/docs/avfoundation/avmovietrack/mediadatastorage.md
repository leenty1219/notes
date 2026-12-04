---
title: "mediaDataStorage"
path: /documentation/avfoundation/avmovietrack/mediadatastorage
url: https://developer.apple.com/documentation/avfoundation/avmovietrack/mediadatastorage
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# mediaDataStorage

*Instance Property*

The storage container for media data added to a track.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
@NSCopying var mediaDataStorage: AVMediaDataStorage? { get }
```

## Discussion

The value of this property is an [`AVMediaDataStorage`](../avmediadatastorage.md) object that indicates the location to which the system writes media data when it’s inserted or appended.

## See Also

### Retrieving track information

- [`alternateGroupID`](alternategroupid.md) — A value that identifies the track as a member of a particular alternate group.
- [`mediaDecodeTimeRange`](mediadecodetimerange.md) — A range of decode times for the track’s media.
- [`mediaPresentationTimeRange`](mediapresentationtimerange.md) — A range of presentation times for the track’s media.
