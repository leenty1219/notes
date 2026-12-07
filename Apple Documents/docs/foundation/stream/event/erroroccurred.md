---
title: "errorOccurred"
path: /documentation/foundation/stream/event/erroroccurred
url: https://developer.apple.com/documentation/foundation/stream/event/erroroccurred
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# errorOccurred

*Type Property*

An error has occurred on the stream.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var errorOccurred: Stream.Event { get }
```

## Mentioned in

- [Uploading streams of data](../../uploading-streams-of-data.md)

## See Also

### Constants

- [`openCompleted`](opencompleted.md) — The open has completed successfully.
- [`hasBytesAvailable`](hasbytesavailable.md) — The stream has bytes to be read.
- [`hasSpaceAvailable`](hasspaceavailable.md) — The stream can accept bytes for writing.
- [`endEncountered`](endencountered.md) — The end of the stream has been reached.
