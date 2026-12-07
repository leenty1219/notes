---
title: "totalSize"
path: /documentation/coremedia/cmbufferqueue/totalsize
url: https://developer.apple.com/documentation/coremedia/cmbufferqueue/totalsize
kind: property
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# totalSize

*Instance Property*

The total size of all buffers in the queue.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var totalSize: Int { get }
```

## See Also

### Inspecting Duration and Timing

- [`duration`](duration.md) — The sum of all durations of buffers in the queue.
- [`firstDecodeTimeStamp`](firstdecodetimestamp.md) — The decode timestamp of the first buffer in the queue.
- [`firstPresentationTimeStamp`](firstpresentationtimestamp.md) — The presentation timestamp of the first buffer in the queue.
- [`endPresentationTimeStamp`](endpresentationtimestamp.md) — The greatest end presentation timestamp.
- [`minDecodeTimeStamp`](mindecodetimestamp.md) — The earliest decode timestamp.
- [`minPresentationTimeStamp`](minpresentationtimestamp.md) — The earliest presentation timestamp.
- [`maxPresentationTimeStamp`](maxpresentationtimestamp.md) — The greatest presentation timestamp.
