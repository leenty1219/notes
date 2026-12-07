---
title: "deleteCharacters(in:)"
path: /documentation/foundation/nsmutableattributedstring/deletecharacters(in:)
url: https://developer.apple.com/documentation/foundation/nsmutableattributedstring/deletecharacters(in:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# deleteCharacters(in:)

*Instance Method*

Deletes the characters in the given range along with their associated attributes.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func deleteCharacters(in range: NSRange)
```

## Parameters

- `range`: A range specifying the characters to delete.

## Discussion

Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if any part of `range` lies beyond the end of the receiver’s characters.

## See Also

### Related Documentation

- [`replaceCharacters(in:with:)`](replacecharacters(in_with_)-1uaw7~da30f1.md) — Replaces the characters and attributes in a given range with the characters and attributes of the given attributed string.

### Changing Characters

- [`replaceCharacters(in:with:)`](replacecharacters(in_with_)-6oq9r~4cd408.md) — Replaces the characters in the given range with the characters of the given string.
