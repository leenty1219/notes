---
title: "CFFileDescriptorContext"
path: /documentation/corefoundation/cffiledescriptorcontext
url: https://developer.apple.com/documentation/corefoundation/cffiledescriptorcontext
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFFileDescriptorContext

*Structure*

Defines a structure for the context of a CFFileDescriptor.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFFileDescriptorContext
```

## Topics

### Initializers

- [`init()`](cffiledescriptorcontext/init().md)
- [`init(version:info:retain:release:copyDescription:)`](cffiledescriptorcontext/init(version_info_retain_release_copydescription_)~ce54f1.md)

### Instance Properties

- [`copyDescription`](cffiledescriptorcontext/copydescription.md) — The callback used to create a descriptive string representation of the CFFileDescriptor.
- [`info`](cffiledescriptorcontext/info.md)
- [`release`](cffiledescriptorcontext/release.md) — The release callback used by the CFFileDescriptor.
- [`retain`](cffiledescriptorcontext/retain.md) — The retain callback used by the CFFileDescriptor.
- [`version`](cffiledescriptorcontext/version.md) — The version number of this structure. If not one of the defined version numbers for this opaque type, the behavior is undefined. The current version of this structure is 0.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)

## See Also

### Data Types

- [`CFFileDescriptorNativeDescriptor`](cffiledescriptornativedescriptor.md) — Defines a type for the native file descriptor.
- [`CFFileDescriptorCallBack`](cffiledescriptorcallback.md) — Defines a structure for a callback for a CFFileDescriptor.
