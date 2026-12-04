---
title: "CFReadStreamClose(_:)"
path: /documentation/corefoundation/cfreadstreamclose(_:)
url: https://developer.apple.com/documentation/corefoundation/cfreadstreamclose(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFReadStreamClose(_:)

*Function*

Closes a readable stream.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFReadStreamClose(_ stream: CFReadStream!)
```

## Parameters

- `stream`: The stream to close.

## Discussion

This function terminates the flow of bytes and releases any system resources required by the stream. The stream is removed from any run loops in which it was scheduled. Once closed, the stream cannot be reopened.

## See Also

### Opening and Closing a Read Stream

- [`CFReadStreamOpen(_:)`](cfreadstreamopen(__)~157122.md) — Opens a stream for reading.
