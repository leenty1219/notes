---
title: "append(referenceOf:optimizeDepth:)"
path: /documentation/coremedia/cmreadonlydatablockbuffer/append(referenceof:optimizedepth:)-5g65c
url: https://developer.apple.com/documentation/coremedia/cmreadonlydatablockbuffer/append(referenceof:optimizedepth:)-5g65c
kind: method
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# append(referenceOf:optimizeDepth:)

*Instance Method*

Append a reference to a range of another block buffer.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
mutating func append(referenceOf other: consuming CMMutableDataBlockBuffer, optimizeDepth: Bool = true)
```

## Parameters

- `optimizeDepth`: Keep the depth of buffer reference graph to a minimum.

## Discussion

The range within the block buffer is not required to be contiguous. Providing out of bounds range will result in a precondition failure.
