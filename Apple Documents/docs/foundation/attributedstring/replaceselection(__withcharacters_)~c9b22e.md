---
title: "replaceSelection(_:withCharacters:)"
path: /documentation/foundation/attributedstring/replaceselection(_:withcharacters:)
url: https://developer.apple.com/documentation/foundation/attributedstring/replaceselection(_:withcharacters:)
kind: method
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# replaceSelection(_:withCharacters:)

*Instance Method*

Replace the selection with new content, attributed with the typing attributes.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
mutating func replaceSelection(_ selection: inout AttributedTextSelection, withCharacters newContent: some Collection<Character>)
```

## Discussion

Operates just like [`replaceSelection(_:with:)`](replaceselection(__with_)~9402e5.md), but applies the typing attributes to the new content before inserting it.
