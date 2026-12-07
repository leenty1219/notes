---
title: "typingAttributes(in:)"
path: /documentation/swiftui/attributedtextselection/typingattributes(in:)
url: https://developer.apple.com/documentation/swiftui/attributedtextselection/typingattributes(in:)
kind: method
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# typingAttributes(in:)

*Instance Method*

Returns the typing attributes for a corresponding text.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func typingAttributes(in text: AttributedString) -> AttributeContainer
```

## Discussion

The typing attributes are the attributes that will be applied to any new characters typed out by the user.

> **Note**
>
> The returned container may contain values for attributes that specify [`runBoundaries`](../../foundation/attributedstringkey/runboundaries.md) and thus might not actually get applied to new content.
