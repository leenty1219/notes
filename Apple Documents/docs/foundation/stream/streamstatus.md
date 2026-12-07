---
title: "streamStatus"
path: /documentation/foundation/stream/streamstatus
url: https://developer.apple.com/documentation/foundation/stream/streamstatus
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# streamStatus

*Instance Property*

Returns the receiver’s status.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var streamStatus: Stream.Status { get }
```

## Return Value

The receiver’s status.

## Discussion

See Constants for a description of the available NSStreamStatus constants.

## See Also

### Getting Stream Information

- [`streamError`](streamerror.md) — Returns an `NSError` object representing the stream error.
