---
title: "containsAttachments"
path: /documentation/foundation/nsattributedstring/containsattachments
url: https://developer.apple.com/documentation/foundation/nsattributedstring/containsattachments
kind: property
module: Foundation
platforms: "macOS 10.0+"
---

# containsAttachments

*Instance Property*

A Boolean value that indicates whether the attribute string contains any attachment attributes.

**Availability:** macOS 10.0+

```swift
var containsAttachments: Bool { get }
```

## Return Value

YES if the attributed string contains any attachment attributes, otherwise NO.

## Discussion

This method checks only for attachment attributes, not for `NSAttachmentCharacter`.
