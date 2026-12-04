---
title: "CFTreeContext"
path: /documentation/corefoundation/cftreecontext
url: https://developer.apple.com/documentation/corefoundation/cftreecontext
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFTreeContext

*Structure*

Structure containing program-defined data and callbacks for a CFTree object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFTreeContext
```

## Topics

### Initializers

- [`init()`](cftreecontext/init().md)
- [`init(version:info:retain:release:copyDescription:)`](cftreecontext/init(version_info_retain_release_copydescription_)~ce54f1.md)

### Instance Properties

- [`copyDescription`](cftreecontext/copydescription.md) — The callback used to provide a description of the `info` field.
- [`info`](cftreecontext/info.md) — A C pointer to a program-defined block of data, referred to as the information pointer.
- [`release`](cftreecontext/release.md) — The callback used to release a previously retained `info` field. If this parameter is not a pointer to a function of the correct prototype, the behavior is undefined. This value may be `NULL`.
- [`retain`](cftreecontext/retain.md) — The callback used to retain the `info` field. If this parameter is not a pointer to a function of the correct prototype, the behavior is undefined. This value may be `NULL`.
- [`version`](cftreecontext/version.md) — The version number of the structure type being passed in as a parameter to a CFTree creation function. This structure is version `0`.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
