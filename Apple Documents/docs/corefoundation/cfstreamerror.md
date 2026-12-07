---
title: "CFStreamError"
path: /documentation/corefoundation/cfstreamerror
url: https://developer.apple.com/documentation/corefoundation/cfstreamerror
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStreamError

*Structure*

The structure returned by [`CFReadStreamGetError(_:)`](cfreadstreamgeterror(__)~f1abd4.md) and [`CFWriteStreamGetError(_:)`](cfwritestreamgeterror(__)~baf42d.md).

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFStreamError
```

## Topics

### Initializers

- [`init()`](cfstreamerror/init().md)
- [`init(domain:error:)`](cfstreamerror/init(domain_error_)~c02ed0.md)

### Instance Properties

- [`domain`](cfstreamerror/domain.md) — The error domain that should be used to interpret the error. See [`CFStreamErrorDomain`](cfstreamerrordomain.md) for possible values. *(deprecated)*
- [`error`](cfstreamerror/error.md) — The error code.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Data Types

- [`CFStreamClientContext`](cfstreamclientcontext.md) — A structure that contains program-defined data and callbacks with which you can configure a stream’s client behavior.
