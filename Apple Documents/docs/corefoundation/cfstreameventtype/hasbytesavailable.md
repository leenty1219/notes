---
title: "hasBytesAvailable"
path: /documentation/corefoundation/cfstreameventtype/hasbytesavailable
url: https://developer.apple.com/documentation/corefoundation/cfstreameventtype/hasbytesavailable
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# hasBytesAvailable

*Type Property*

The stream has bytes to be read.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var hasBytesAvailable: CFStreamEventType { get }
```

## See Also

### Constants

- [`openCompleted`](opencompleted.md) — The open has completed successfully.
- [`canAcceptBytes`](canacceptbytes.md) — The stream can accept bytes for writing.
- [`errorOccurred`](erroroccurred.md) — An error has occurred on the stream.
- [`endEncountered`](endencountered.md) — The end of the stream has been reached.
