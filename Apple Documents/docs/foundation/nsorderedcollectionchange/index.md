---
title: "index"
path: /documentation/foundation/nsorderedcollectionchange/index
url: https://developer.apple.com/documentation/foundation/nsorderedcollectionchange/index
kind: property
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# index

*Instance Property*

The index location of the change.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var index: Int { get }
```

## See Also

### Accessing the Change

- [`changeType`](changetype.md) — The type of change.
- [`object`](object.md) — An object the change inserts or removes.
- [`associatedIndex`](associatedindex.md) — When this property is set to a value other than [`NSNotFound`](../nsnotfound-9t5v2.md), the receiver is one half of a move, and this value is the index of the change’s counterpart of the opposite type in the diff.
