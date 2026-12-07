---
title: "insert(_:at:)"
path: /documentation/foundation/attributedstring/insert(_:at:)
url: https://developer.apple.com/documentation/foundation/attributedstring/insert(_:at:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# insert(_:at:)

*Instance Method*

Inserts the specified string at a specific index in the attributed string.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
mutating func insert(_ s: some AttributedStringProtocol, at index: AttributedString.Index)
```

## Parameters

- `s`: The string to insert.
- `index`: The index that indicates where to insert the string.

## See Also

### Modifying an Attributed String

- [`AttributedString.Index`](index.md) — A type that represents the position of a character or code unit within an attributed string.
- [`removeSubrange(_:)`](removesubrange(__)~2102cc.md) — Removes a range of characters from the attributed string.
- [`replaceSubrange(_:with:)`](replacesubrange(__with_)~d12b56.md) — Replaces the contents in a range of the attributed string.
