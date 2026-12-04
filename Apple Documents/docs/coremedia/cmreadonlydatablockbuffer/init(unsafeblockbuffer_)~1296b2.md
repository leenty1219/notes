---
title: "init(unsafeBlockBuffer:)"
path: /documentation/coremedia/cmreadonlydatablockbuffer/init(unsafeblockbuffer:)
url: https://developer.apple.com/documentation/coremedia/cmreadonlydatablockbuffer/init(unsafeblockbuffer:)
kind: init
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(unsafeBlockBuffer:)

*Initializer*

Create a readonly block buffer from an existing block buffer.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init(unsafeBlockBuffer: sending CMBlockBuffer)
```

## Parameters

- `unsafeBlockBuffer`: The [`CMBlockBuffer`](../cmblockbuffer.md) which will be subsumed by the new instance.

## Discussion

This init will make sure that all memory referenced by `unsafeBlockBuffer` is allocated by calling [`assureBlockMemory()`](../cmblockbuffer/assureblockmemory().md).
