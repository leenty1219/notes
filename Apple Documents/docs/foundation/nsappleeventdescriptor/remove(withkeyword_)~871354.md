---
title: "remove(withKeyword:)"
path: /documentation/foundation/nsappleeventdescriptor/remove(withkeyword:)
url: https://developer.apple.com/documentation/foundation/nsappleeventdescriptor/remove(withkeyword:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# remove(withKeyword:)

*Instance Method*

Removes the receiver’s descriptor identified by the specified keyword.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func remove(withKeyword keyword: AEKeyword)
```

## Parameters

- `keyword`: A keyword (a four-character code) that identifies the descriptor to remove.

## Discussion

The receiver must be an Apple event or Apple event record. Currently provides no indication if an error occurs.

## See Also

### Working With Record Descriptors

- [`forKeyword(_:)`](forkeyword(__)~8e79d8.md) — Returns the receiver’s descriptor for the specified keyword.
- [`keywordForDescriptor(at:)`](keywordfordescriptor(at_)~c4d7b5.md) — Returns the keyword for the descriptor at the specified (one-based) position in the receiver.
- [`setDescriptor(_:forKeyword:)`](setdescriptor(__forkeyword_)~fa1a6b.md) — Adds a descriptor, identified by a keyword, to the receiver.
