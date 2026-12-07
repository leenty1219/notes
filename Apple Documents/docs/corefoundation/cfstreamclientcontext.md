---
title: "CFStreamClientContext"
path: /documentation/corefoundation/cfstreamclientcontext
url: https://developer.apple.com/documentation/corefoundation/cfstreamclientcontext
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStreamClientContext

*Structure*

A structure that contains program-defined data and callbacks with which you can configure a stream’s client behavior.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFStreamClientContext
```

## Topics

### Initializers

- [`init()`](cfstreamclientcontext/init().md)
- [`init(version:info:retain:release:copyDescription:)`](cfstreamclientcontext/init(version_info_retain_release_copydescription_)~ce54f1.md)

### Instance Properties

- [`copyDescription`](cfstreamclientcontext/copydescription.md) — A copy description callback for your program-defined `info` pointer. Can be `NULL`.
- [`info`](cfstreamclientcontext/info.md) — An arbitrary pointer to program-defined data, which can be associated with the client. This pointer is passed to the callbacks defined in the context and to the client callback function [`CFReadStreamClientCallBack`](cfreadstreamclientca...
- [`release`](cfstreamclientcontext/release.md) — A release callback for your program-defined `info` pointer. Can be `NULL`.
- [`retain`](cfstreamclientcontext/retain.md) — A retain callback for your program-defined `info` pointer. Can be `NULL`.
- [`version`](cfstreamclientcontext/version.md) — Version number of the structure. Must be `0`.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
