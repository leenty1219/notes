---
title: "firstPresentationTimeStamp"
path: /documentation/coremedia/cmbufferqueue/firstpresentationtimestamp
url: https://developer.apple.com/documentation/coremedia/cmbufferqueue/firstpresentationtimestamp
kind: property
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# firstPresentationTimeStamp

*Instance Property*

The presentation timestamp of the first buffer in the queue.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var firstPresentationTimeStamp: CMTime { get }
```

## See Also

### Inspecting Duration and Timing

- [`duration`](duration.md) — The sum of all durations of buffers in the queue.
- [`totalSize`](totalsize.md) — The total size of all buffers in the queue.
- [`firstDecodeTimeStamp`](firstdecodetimestamp.md) — The decode timestamp of the first buffer in the queue.
- [`endPresentationTimeStamp`](endpresentationtimestamp.md) — The greatest end presentation timestamp.
- [`minDecodeTimeStamp`](mindecodetimestamp.md) — The earliest decode timestamp.
- [`minPresentationTimeStamp`](minpresentationtimestamp.md) — The earliest presentation timestamp.
- [`maxPresentationTimeStamp`](maxpresentationtimestamp.md) — The greatest presentation timestamp.
