---
title: "CFMachPortContext"
path: /documentation/corefoundation/cfmachportcontext
url: https://developer.apple.com/documentation/corefoundation/cfmachportcontext
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMachPortContext

*Structure*

A structure that contains program-defined data and callbacks with which you can configure a CFMachPort object’s behavior.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFMachPortContext
```

## Topics

### Initializers

- [`init()`](cfmachportcontext/init().md)
- [`init(version:info:retain:release:copyDescription:)`](cfmachportcontext/init(version_info_retain_release_copydescription_)~ce54f1.md)

### Instance Properties

- [`copyDescription`](cfmachportcontext/copydescription.md) — A copy description callback for your program-defined `info` pointer. Can be `NULL`.
- [`info`](cfmachportcontext/info.md) — An arbitrary pointer to program-defined data, which can be associated with the CFMachPort object at creation time. This pointer is passed to all the callbacks defined in the context.
- [`release`](cfmachportcontext/release.md) — A release callback for your program-defined `info` pointer. Can be `NULL`.
- [`retain`](cfmachportcontext/retain.md) — A retain callback for your program-defined `info` pointer. Can be `NULL`.
- [`version`](cfmachportcontext/version.md) — Version number of the structure. Must be `0`.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
