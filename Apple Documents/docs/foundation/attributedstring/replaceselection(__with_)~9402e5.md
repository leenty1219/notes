---
title: "replaceSelection(_:with:)"
path: /documentation/foundation/attributedstring/replaceselection(_:with:)
url: https://developer.apple.com/documentation/foundation/attributedstring/replaceselection(_:with:)
kind: method
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# replaceSelection(_:with:)

*Instance Method*

Replace the selection with new attributed content.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
mutating func replaceSelection(_ selection: inout AttributedTextSelection, with newContent: some AttributedStringProtocol)
```

## Discussion

In the case the selection is an insertion point, the `newContent` gets inserted at the caret location and the caret is moved to after the new content.

In the case where the selection spans one or multiple characters, those characters are removed and the new content is inserted at location of the first selected character.
