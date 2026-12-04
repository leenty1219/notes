---
title: "removeCharacters(in:)"
path: /documentation/foundation/nsmutablecharacterset/removecharacters(in:)-762gt
url: https://developer.apple.com/documentation/foundation/nsmutablecharacterset/removecharacters(in:)-762gt
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeCharacters(in:)

*Instance Method*

Removes from the receiver the characters in a given string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeCharacters(in aString: String)
```

## Parameters

- `aString`: The characters to remove from the receiver.

## Discussion

This method has no effect if `aString` is empty.

## See Also

### Adding and Removing Characters

- [`addCharacters(in:)`](addcharacters(in_)-4ppyw~98d706.md) — Adds to the receiver the characters whose Unicode values are in a given range.
- [`removeCharacters(in:)`](removecharacters(in_)-70nqp~e52a77.md) — Removes from the receiver the characters whose Unicode values are in a given range.
- [`addCharacters(in:)`](addcharacters(in_)-7q02~59a706.md) — Adds to the receiver the characters in a given string.
