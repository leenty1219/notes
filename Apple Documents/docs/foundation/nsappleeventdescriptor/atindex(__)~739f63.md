---
title: "atIndex(_:)"
path: /documentation/foundation/nsappleeventdescriptor/atindex(_:)
url: https://developer.apple.com/documentation/foundation/nsappleeventdescriptor/atindex(_:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# atIndex(_:)

*Instance Method*

Returns the descriptor at the specified (one-based) position in the receiving descriptor list.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func atIndex(_ index: Int) -> NSAppleEventDescriptor?
```

## Parameters

- `index`: The one-based descriptor list position of the descriptor to return.

## Return Value

The descriptor from the specified position (one-based) in the descriptor list, or `nil` if the specified descriptor cannot be obtained.

## See Also

### Working With List Descriptors

- [`insert(_:at:)`](insert(__at_)~2422c5.md) — Inserts a descriptor at the specified (one-based) position in the receiving descriptor list, replacing the existing descriptor, if any, at that position.
- [`remove(at:)`](remove(at_)~3e0c99.md) — Removes the descriptor at the specified (one-based) position in the receiving descriptor list.
