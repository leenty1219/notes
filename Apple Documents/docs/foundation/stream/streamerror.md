---
title: "streamError"
path: /documentation/foundation/stream/streamerror
url: https://developer.apple.com/documentation/foundation/stream/streamerror
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# streamError

*Instance Property*

Returns an `NSError` object representing the stream error.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var streamError: (any Error)? { get }
```

## Return Value

An `NSError` object representing the stream error, or `nil` if no error has been encountered.

## See Also

### Getting Stream Information

- [`streamStatus`](streamstatus.md) — Returns the receiver’s status.
