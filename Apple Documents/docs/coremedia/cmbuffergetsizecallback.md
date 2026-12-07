---
title: "CMBufferGetSizeCallback"
path: /documentation/coremedia/cmbuffergetsizecallback
url: https://developer.apple.com/documentation/coremedia/cmbuffergetsizecallback
kind: typealias
module: Core Media
platforms: "iOS 7.1+, iPadOS 7.1+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBufferGetSizeCallback

*Type Alias*

A client callback that returns a size.

**Availability:** iOS 7.1+, iPadOS 7.1+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias CMBufferGetSizeCallback = (CMBuffer, UnsafeMutableRawPointer?) -> Int
```

## Parameters

- `buf`: The buffer being interrogated.
- `refcon`: The client refcon. Can be `NULL`.

## See Also

### Data Types

- [`CMSampleBuffer`](cmsamplebuffer.md) — A reference to a buffer of media data.
- [Sample Buffer Flags](sample-buffer-flags.md) — Flags that customize the behavior of framework operations.
- [`CMSampleTimingInfo`](cmsampletiminginfo.md) — A collection of timing information for a sample in a sample buffer.
- [`CMBuffer`](cmbuffer.md) — A reference to a buffer object.
- [`CMItemIndex`](cmitemindex.md) — A datatype that represents an item index.
- [`CMItemCount`](cmitemcount.md) — A datatype that represents an item count.
- [`CMPersistentTrackID`](cmpersistenttrackid.md) — A datatype that represents a persistent track identifier.
- [`CMMuxedStreamType`](cmmuxedstreamtype.md) — A datatype that represents a muxed stream of data.
