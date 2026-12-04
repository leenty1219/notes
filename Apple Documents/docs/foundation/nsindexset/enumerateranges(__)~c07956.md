---
title: "enumerateRanges(_:)"
path: /documentation/foundation/nsindexset/enumerateranges(_:)
url: https://developer.apple.com/documentation/foundation/nsindexset/enumerateranges(_:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# enumerateRanges(_:)

*Instance Method*

Executes a given block using each object in the index set, in the specified ranges.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func enumerateRanges(_ block: (NSRange, UnsafeMutablePointer<ObjCBool>) -> Void)
```

## Parameters

- `block`: The block to apply to elements in the index set.

  The block takes two arguments:

  - **range**: The range of objects of the elements in the index set.
- **stop**: A reference to a Boolean value. The block can set the value to [`true`](../../swift/true.md) to stop further processing of the array. The stop argument is an out-only argument. You should only ever set this Boolean to [`true`](../../swift/true.md) within the Block.

## Discussion

If the Block parameter is `nil` this method will raise an exception.

This method executes synchronously.

## See Also

### Enumerating Index Set Content

- [`enumerateRanges(in:options:using:)`](enumerateranges(in_options_using_)~7a59ea.md) — Enumerates over the ranges in the range of objects using the block
- [`enumerateRanges(options:using:)`](enumerateranges(options_using_)~1fdbde.md) — Executes a given block using each object in the index set, in the specified ranges.
