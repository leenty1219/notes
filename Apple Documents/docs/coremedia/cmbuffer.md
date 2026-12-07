---
title: "CMBuffer"
path: /documentation/coremedia/cmbuffer
url: https://developer.apple.com/documentation/coremedia/cmbuffer
kind: typealias
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBuffer

*Type Alias*

A reference to a buffer object.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias CMBuffer = CFTypeRef
```

## Discussion

A `CMBuffer` can be an instance of any Core Foundation type, as long as a `getDuration` callback can be provided. Commonly used types are `CMSampleBuffer` and `CVPixelBuffer`.

## See Also

### Data Types

- [`CMSampleBuffer`](cmsamplebuffer.md) — A reference to a buffer of media data.
- [Sample Buffer Flags](sample-buffer-flags.md) — Flags that customize the behavior of framework operations.
- [`CMSampleTimingInfo`](cmsampletiminginfo.md) — A collection of timing information for a sample in a sample buffer.
- [`CMBufferGetSizeCallback`](cmbuffergetsizecallback.md) — A client callback that returns a size.
- [`CMItemIndex`](cmitemindex.md) — A datatype that represents an item index.
- [`CMItemCount`](cmitemcount.md) — A datatype that represents an item count.
- [`CMPersistentTrackID`](cmpersistenttrackid.md) — A datatype that represents a persistent track identifier.
- [`CMMuxedStreamType`](cmmuxedstreamtype.md) — A datatype that represents a muxed stream of data.
