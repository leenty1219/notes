---
title: "CFWriteStreamClose(_:)"
path: /documentation/corefoundation/cfwritestreamclose(_:)
url: https://developer.apple.com/documentation/corefoundation/cfwritestreamclose(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFWriteStreamClose(_:)

*Function*

Closes a writable stream.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFWriteStreamClose(_ stream: CFWriteStream!)
```

## Parameters

- `stream`: The stream to close.

## Discussion

This function terminates the flow of bytes and releases any system resources required by the stream. The stream is removed from any run loops in which it was scheduled. Once closed, the stream cannot be reopened.

## See Also

### Opening and Closing a Stream

- [`CFWriteStreamOpen(_:)`](cfwritestreamopen(__)~60b07e.md) — Opens a stream for writing.
