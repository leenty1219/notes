---
title: "CFSocketContext"
path: /documentation/corefoundation/cfsocketcontext
url: https://developer.apple.com/documentation/corefoundation/cfsocketcontext
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSocketContext

*Structure*

A structure that contains program-defined data and callbacks with which you can configure a CFSocket object’s behavior.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFSocketContext
```

## Topics

### Initializers

- [`init()`](cfsocketcontext/init().md)
- [`init(version:info:retain:release:copyDescription:)`](cfsocketcontext/init(version_info_retain_release_copydescription_)~ce54f1.md)

### Instance Properties

- [`copyDescription`](cfsocketcontext/copydescription.md) — A copy description callback for your program-defined `info` pointer. Can be `NULL`.
- [`info`](cfsocketcontext/info.md) — An arbitrary pointer to program-defined data, which can be associated with the CFSocket object at creation time. This pointer is passed to all the callbacks defined in the context.
- [`release`](cfsocketcontext/release.md) — A release callback for your program-defined `info` pointer. Can be `NULL`.
- [`retain`](cfsocketcontext/retain.md) — A retain callback for your program-defined `info` pointer. Can be `NULL`.
- [`version`](cfsocketcontext/version.md) — Version number of the structure. Must be `0`.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)

## See Also

### Data Types

- [`CFSocketNativeHandle`](cfsocketnativehandle.md) — Type for the platform-specific native socket handle.
- [`CFSocketSignature`](cfsocketsignature.md) — A structure that fully specifies the communication protocol and connection address of a CFSocket object.
