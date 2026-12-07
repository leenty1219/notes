---
title: "endEncountered"
path: /documentation/foundation/stream/event/endencountered
url: https://developer.apple.com/documentation/foundation/stream/event/endencountered
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# endEncountered

*Type Property*

The end of the stream has been reached.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var endEncountered: Stream.Event { get }
```

## See Also

### Constants

- [`openCompleted`](opencompleted.md) — The open has completed successfully.
- [`hasBytesAvailable`](hasbytesavailable.md) — The stream has bytes to be read.
- [`hasSpaceAvailable`](hasspaceavailable.md) — The stream can accept bytes for writing.
- [`errorOccurred`](erroroccurred.md) — An error has occurred on the stream.
