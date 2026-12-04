---
title: "CFMessagePortContext"
path: /documentation/corefoundation/cfmessageportcontext
url: https://developer.apple.com/documentation/corefoundation/cfmessageportcontext
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMessagePortContext

*Structure*

A structure that contains program-defined data and callbacks with which you can configure a CFMessagePort object’s behavior.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFMessagePortContext
```

## Topics

### Initializers

- [`init()`](cfmessageportcontext/init().md)
- [`init(version:info:retain:release:copyDescription:)`](cfmessageportcontext/init(version_info_retain_release_copydescription_)~ce54f1.md)

### Instance Properties

- [`copyDescription`](cfmessageportcontext/copydescription.md) — A copy description callback for your program-defined `info` pointer. Can be `NULL`.
- [`info`](cfmessageportcontext/info.md) — An arbitrary pointer to program-defined data, which can be associated with the message port at creation time. This pointer is passed to all the callbacks defined in the context.
- [`release`](cfmessageportcontext/release.md) — A release callback for your program-defined `info` pointer. Can be `NULL`.
- [`retain`](cfmessageportcontext/retain.md) — A retain callback for your program-defined `info` pointer. Can be `NULL`.
- [`version`](cfmessageportcontext/version.md) — Version number of the structure. Must be `0`.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
