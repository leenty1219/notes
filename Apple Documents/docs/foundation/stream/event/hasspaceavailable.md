---
title: "hasSpaceAvailable"
path: /documentation/foundation/stream/event/hasspaceavailable
url: https://developer.apple.com/documentation/foundation/stream/event/hasspaceavailable
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# hasSpaceAvailable

*Type Property*

The stream can accept bytes for writing.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var hasSpaceAvailable: Stream.Event { get }
```

## Mentioned in

- [Uploading streams of data](../../uploading-streams-of-data.md)

## See Also

### Constants

- [`openCompleted`](opencompleted.md) — The open has completed successfully.
- [`hasBytesAvailable`](hasbytesavailable.md) — The stream has bytes to be read.
- [`errorOccurred`](erroroccurred.md) — An error has occurred on the stream.
- [`endEncountered`](endencountered.md) — The end of the stream has been reached.
