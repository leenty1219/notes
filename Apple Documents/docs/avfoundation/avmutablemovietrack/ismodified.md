---
title: "isModified"
path: /documentation/avfoundation/avmutablemovietrack/ismodified
url: https://developer.apple.com/documentation/avfoundation/avmutablemovietrack/ismodified
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# isModified

*Instance Property*

A Boolean value that indicates whether a track is in a modified state.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
var isModified: Bool { get set }
```

## Discussion

This property is `YES` when the `AVMutableMovieTrack` object has been modified since it was created, was last written, or had its modified state cleared.

## See Also

### Configuring track information

- [`alternateGroupID`](alternategroupid.md) — A number that identifies the track as a member of a particular alternate group.
- [`mediaDataStorage`](mediadatastorage.md) — A storage container for the media data to be added to a track.
- [`sampleReferenceBaseURL`](samplereferencebaseurl.md) — The base URL for sample references.
