---
title: "changeType"
path: /documentation/foundation/nsorderedcollectionchange/changetype
url: https://developer.apple.com/documentation/foundation/nsorderedcollectionchange/changetype
kind: property
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# changeType

*Instance Property*

The type of change.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var changeType: NSCollectionChangeType { get }
```

## See Also

### Accessing the Change

- [`index`](index.md) — The index location of the change.
- [`object`](object.md) — An object the change inserts or removes.
- [`associatedIndex`](associatedindex.md) — When this property is set to a value other than [`NSNotFound`](../nsnotfound-9t5v2.md), the receiver is one half of a move, and this value is the index of the change’s counterpart of the opposite type in the diff.
