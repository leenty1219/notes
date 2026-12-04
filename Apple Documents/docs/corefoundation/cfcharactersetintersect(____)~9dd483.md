---
title: "CFCharacterSetIntersect(_:_:)"
path: /documentation/corefoundation/cfcharactersetintersect(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfcharactersetintersect(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCharacterSetIntersect(_:_:)

*Function*

Forms an intersection of two character sets.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCharacterSetIntersect(_ theSet: CFMutableCharacterSet!, _ theOtherSet: CFCharacterSet!)
```

## Parameters

- `theSet`: The source character set, modified by intersection with `theOtherSet`.
- `theOtherSet`: The character set with which the intersection is formed.

## See Also

### Logical Operations

- [`CFCharacterSetInvert(_:)`](cfcharactersetinvert(__)~7a0c4f.md) — Inverts the content of a given character set.
- [`CFCharacterSetUnion(_:_:)`](cfcharactersetunion(____)~b16648.md) — Forms the union of two character sets.
