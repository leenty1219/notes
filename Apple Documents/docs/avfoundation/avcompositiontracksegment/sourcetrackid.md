---
title: "sourceTrackID"
path: /documentation/avfoundation/avcompositiontracksegment/sourcetrackid
url: https://developer.apple.com/documentation/avfoundation/avcompositiontracksegment/sourcetrackid
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# sourceTrackID

*Instance Property*

An identifier of a track in the container file whose media this track segment presents.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var sourceTrackID: CMPersistentTrackID { get }
```

## See Also

### Accessing segment properties

- [`sourceURL`](sourceurl.md) — A URL of the container file whose media this track segment presents.
- [`isEmpty`](isempty.md) — A Boolean value that indicates whether the segment is empty.
