---
title: "CFCharacterSetUnion(_:_:)"
path: /documentation/corefoundation/cfcharactersetunion(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfcharactersetunion(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCharacterSetUnion(_:_:)

*Function*

Forms the union of two character sets.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCharacterSetUnion(_ theSet: CFMutableCharacterSet!, _ theOtherSet: CFCharacterSet!)
```

## Parameters

- `theSet`: The source character set, modified by union with `theOtherSet`.
- `theOtherSet`: The character set with which the union is formed.

## See Also

### Logical Operations

- [`CFCharacterSetIntersect(_:_:)`](cfcharactersetintersect(____)~9dd483.md) — Forms an intersection of two character sets.
- [`CFCharacterSetInvert(_:)`](cfcharactersetinvert(__)~7a0c4f.md) — Inverts the content of a given character set.
