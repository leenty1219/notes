---
title: "inputItems"
path: /documentation/foundation/nsextensioncontext/inputitems
url: https://developer.apple.com/documentation/foundation/nsextensioncontext/inputitems
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# inputItems

*Instance Property*

The list of input [`NSExtensionItem`](../nsextensionitem.md) objects associated with the context.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var inputItems: [Any] { get }
```

## Discussion

If the context has no input items, this array is empty.
