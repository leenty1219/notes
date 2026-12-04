---
title: "setDescriptor(_:forKeyword:)"
path: /documentation/foundation/nsappleeventdescriptor/setdescriptor(_:forkeyword:)
url: https://developer.apple.com/documentation/foundation/nsappleeventdescriptor/setdescriptor(_:forkeyword:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# setDescriptor(_:forKeyword:)

*Instance Method*

Adds a descriptor, identified by a keyword, to the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func setDescriptor(_ descriptor: NSAppleEventDescriptor, forKeyword keyword: AEKeyword)
```

## Parameters

- `descriptor`: The descriptor to add to the receiver.
- `keyword`: A keyword (a four-character code) that identifies the descriptor to add. If a descriptor with that keyword already exists in the receiver, it is replaced.

## Discussion

The receiver must be an Apple event or Apple event record. Currently provides no indication if an error occurs.

## See Also

### Working With Record Descriptors

- [`forKeyword(_:)`](forkeyword(__)~8e79d8.md) — Returns the receiver’s descriptor for the specified keyword.
- [`keywordForDescriptor(at:)`](keywordfordescriptor(at_)~c4d7b5.md) — Returns the keyword for the descriptor at the specified (one-based) position in the receiver.
- [`remove(withKeyword:)`](remove(withkeyword_)~871354.md) — Removes the receiver’s descriptor identified by the specified keyword.
