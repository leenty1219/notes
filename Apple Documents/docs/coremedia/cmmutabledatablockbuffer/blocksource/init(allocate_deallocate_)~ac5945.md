---
title: "init(allocate:deallocate:)"
path: /documentation/coremedia/cmmutabledatablockbuffer/blocksource/init(allocate:deallocate:)
url: https://developer.apple.com/documentation/coremedia/cmmutabledatablockbuffer/blocksource/init(allocate:deallocate:)
kind: init
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(allocate:deallocate:)

*Initializer*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init(allocate: @escaping @Sendable (Int) -> UnsafeMutableRawBufferPointer, deallocate: @escaping @Sendable (UnsafeMutableRawBufferPointer) -> Void)
```
