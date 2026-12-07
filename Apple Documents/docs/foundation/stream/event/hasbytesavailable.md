---
title: "hasBytesAvailable"
path: /documentation/foundation/stream/event/hasbytesavailable
url: https://developer.apple.com/documentation/foundation/stream/event/hasbytesavailable
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# hasBytesAvailable

*Type Property*

The stream has bytes to be read.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var hasBytesAvailable: Stream.Event { get }
```

## See Also

### Constants

- [`openCompleted`](opencompleted.md) — The open has completed successfully.
- [`hasSpaceAvailable`](hasspaceavailable.md) — The stream can accept bytes for writing.
- [`errorOccurred`](erroroccurred.md) — An error has occurred on the stream.
- [`endEncountered`](endencountered.md) — The end of the stream has been reached.
