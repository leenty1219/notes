---
title: "remove(at:)"
path: /documentation/foundation/nsappleeventdescriptor/remove(at:)
url: https://developer.apple.com/documentation/foundation/nsappleeventdescriptor/remove(at:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# remove(at:)

*Instance Method*

Removes the descriptor at the specified (one-based) position in the receiving descriptor list.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func remove(at index: Int)
```

## Parameters

- `index`: The one-based position of the descriptor to remove.

## Discussion

The receiver must be a list descriptor. The  indices are one-based. Currently provides no indication if an error occurs.

## See Also

### Working With List Descriptors

- [`atIndex(_:)`](atindex(__)~739f63.md) — Returns the descriptor at the specified (one-based) position in the receiving descriptor list.
- [`insert(_:at:)`](insert(__at_)~2422c5.md) — Inserts a descriptor at the specified (one-based) position in the receiving descriptor list, replacing the existing descriptor, if any, at that position.
