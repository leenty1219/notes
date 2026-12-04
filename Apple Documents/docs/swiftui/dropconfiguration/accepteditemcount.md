---
title: "acceptedItemCount"
path: /documentation/swiftui/dropconfiguration/accepteditemcount
url: https://developer.apple.com/documentation/swiftui/dropconfiguration/accepteditemcount
kind: property
module: SwiftUI
platforms: "macOS 26.0+"
---

# acceptedItemCount

*Instance Property*

Specifies the number of items that the drop side wants to accept.

**Availability:** macOS 26.0+

```swift
var acceptedItemCount: Int? { get set }
```

## Discussion

Some drop destinations can accept only a limited number of dropped items. On macOS, the number is displayed as a cursor badge.
