---
title: "sampleIsFullSync"
path: /documentation/avfoundation/avsamplecursorsyncinfo/sampleisfullsync
url: https://developer.apple.com/documentation/avfoundation/avsamplecursorsyncinfo/sampleisfullsync
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# sampleIsFullSync

*Instance Property*

A Boolean value that indicates whether a sample is a full sync sample.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var sampleIsFullSync: ObjCBool
```

## Discussion

A full sync sample, also called a Instantaneous Decoder Refresh sample, is sufficient in itself to completely resynchronize a decoder.

## See Also

### Sync information

- [`sampleIsPartialSync`](sampleispartialsync.md) — A Boolean value that indicates whether a sample is a partial sync sample.
- [`sampleIsDroppable`](sampleisdroppable.md) — A Boolean value that indicates whether a sample is droppable.
