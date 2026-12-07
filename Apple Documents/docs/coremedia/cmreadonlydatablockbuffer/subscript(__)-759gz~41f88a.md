---
title: "subscript(_:)"
path: /documentation/coremedia/cmreadonlydatablockbuffer/subscript(_:)-759gz
url: https://developer.apple.com/documentation/coremedia/cmreadonlydatablockbuffer/subscript(_:)-759gz
kind: subscript
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# subscript(_:)

*Instance Subscript*

Creates a new block buffer that references a subrange of this block buffer.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
subscript(range: Range<CMReadOnlyDataBlockBuffer.Index>) -> CMReadOnlyDataBlockBuffer { get }
```
