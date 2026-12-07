---
title: "isEmpty"
path: /documentation/coremedia/cmreadonlydatablockbuffer/isempty
url: https://developer.apple.com/documentation/coremedia/cmreadonlydatablockbuffer/isempty
kind: property
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# isEmpty

*Instance Property*

Indicates whether the block buffer is empty.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var isEmpty: Bool { get }
```

## Discussion

Indicates whether the block buffer is empty, i.e., devoid of any memory blocks or block buffer references. Note that a block buffer containing a not-yet allocated memory block is not considered empty.
