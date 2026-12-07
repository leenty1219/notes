---
title: "keywordForDescriptor(at:)"
path: /documentation/foundation/nsappleeventdescriptor/keywordfordescriptor(at:)
url: https://developer.apple.com/documentation/foundation/nsappleeventdescriptor/keywordfordescriptor(at:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# keywordForDescriptor(at:)

*Instance Method*

Returns the keyword for the descriptor at the specified (one-based) position in the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func keywordForDescriptor(at index: Int) -> AEKeyword
```

## Parameters

- `index`: The one-based descriptor list position of the descriptor to get the keyword for.

## Return Value

The keyword (a four-character code) for the descriptor at the one-based location specified by `anIndex`, or 0 if an error occurs.

## See Also

### Working With Record Descriptors

- [`forKeyword(_:)`](forkeyword(__)~8e79d8.md) — Returns the receiver’s descriptor for the specified keyword.
- [`remove(withKeyword:)`](remove(withkeyword_)~871354.md) — Removes the receiver’s descriptor identified by the specified keyword.
- [`setDescriptor(_:forKeyword:)`](setdescriptor(__forkeyword_)~fa1a6b.md) — Adds a descriptor, identified by a keyword, to the receiver.
