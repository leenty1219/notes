---
title: "isContiguous"
path: /documentation/coremedia/cmreadonlydatablockbuffer/iscontiguous
url: https://developer.apple.com/documentation/coremedia/cmreadonlydatablockbuffer/iscontiguous
kind: property
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# isContiguous

*Instance Property*

Determine whether the block buffer is contiguous.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var isContiguous: Bool { get }
```

## Discussion

`true` if block buffer references a single contiguous memory block `false` otherwise. Also `false` if the buffer is empty.
