---
title: "init(version:AllocateBlock:FreeBlock:refCon:)"
path: /documentation/coremedia/cmblockbuffercustomblocksource/init(version:allocateblock:freeblock:refcon:)
url: https://developer.apple.com/documentation/coremedia/cmblockbuffercustomblocksource/init(version:allocateblock:freeblock:refcon:)
kind: init
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(version:AllocateBlock:FreeBlock:refCon:)

*Initializer*

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(version: UInt32, AllocateBlock: ((UnsafeMutableRawPointer?, Int) -> UnsafeMutableRawPointer?)?, FreeBlock: ((UnsafeMutableRawPointer?, UnsafeMutableRawPointer, Int) -> Void)?, refCon: UnsafeMutableRawPointer?)
```

## See Also

### Initializers

- [`init()`](init().md)
