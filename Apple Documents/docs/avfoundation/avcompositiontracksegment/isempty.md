---
title: "isEmpty"
path: /documentation/avfoundation/avcompositiontracksegment/isempty
url: https://developer.apple.com/documentation/avfoundation/avcompositiontracksegment/isempty
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# isEmpty

*Instance Property*

A Boolean value that indicates whether the segment is empty.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var isEmpty: Bool { get }
```

## Discussion

An empty segment has a valid target time range, but its [`sourceURL`](sourceurl.md) value is `nil` and the source start time is [`invalid`](../../coremedia/cmtime/invalid.md). It doesn’t set values for its other properties.

## See Also

### Accessing segment properties

- [`sourceURL`](sourceurl.md) — A URL of the container file whose media this track segment presents.
- [`sourceTrackID`](sourcetrackid.md) — An identifier of a track in the container file whose media this track segment presents.
