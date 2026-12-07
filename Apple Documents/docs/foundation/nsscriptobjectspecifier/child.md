---
title: "child"
path: /documentation/foundation/nsscriptobjectspecifier/child
url: https://developer.apple.com/documentation/foundation/nsscriptobjectspecifier/child
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# child

*Instance Property*

Sets the receiver’s child reference.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
unowned(unsafe) var child: NSScriptObjectSpecifier? { get set }
```

## Parameters

- `child`: The receiver’s child reference.

## Discussion

Do not invoke this method directly; it is automatically invoked by [`container`](container.md).
