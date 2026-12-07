---
title: "forKeyword(_:)"
path: /documentation/foundation/nsappleeventdescriptor/forkeyword(_:)
url: https://developer.apple.com/documentation/foundation/nsappleeventdescriptor/forkeyword(_:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# forKeyword(_:)

*Instance Method*

Returns the receiver’s descriptor for the specified keyword.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func forKeyword(_ keyword: AEKeyword) -> NSAppleEventDescriptor?
```

## Parameters

- `keyword`: A keyword (a four-character code) that identifies the descriptor to obtain.

## Return Value

A descriptor for the specified keyword, or `nil` if an error occurs.

## See Also

### Working With Record Descriptors

- [`keywordForDescriptor(at:)`](keywordfordescriptor(at_)~c4d7b5.md) — Returns the keyword for the descriptor at the specified (one-based) position in the receiver.
- [`remove(withKeyword:)`](remove(withkeyword_)~871354.md) — Removes the receiver’s descriptor identified by the specified keyword.
- [`setDescriptor(_:forKeyword:)`](setdescriptor(__forkeyword_)~fa1a6b.md) — Adds a descriptor, identified by a keyword, to the receiver.
