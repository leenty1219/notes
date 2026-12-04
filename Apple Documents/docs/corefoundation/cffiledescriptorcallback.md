---
title: "CFFileDescriptorCallBack"
path: /documentation/corefoundation/cffiledescriptorcallback
url: https://developer.apple.com/documentation/corefoundation/cffiledescriptorcallback
kind: typealias
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFFileDescriptorCallBack

*Type Alias*

Defines a structure for a callback for a CFFileDescriptor.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CFFileDescriptorCallBack = (CFFileDescriptor?, CFOptionFlags, UnsafeMutableRawPointer?) -> Void
```

## See Also

### Data Types

- [`CFFileDescriptorNativeDescriptor`](cffiledescriptornativedescriptor.md) — Defines a type for the native file descriptor.
- [`CFFileDescriptorContext`](cffiledescriptorcontext.md) — Defines a structure for the context of a CFFileDescriptor.
