---
title: "addCharacters(in:)"
path: /documentation/foundation/nsmutablecharacterset/addcharacters(in:)-7q02
url: https://developer.apple.com/documentation/foundation/nsmutablecharacterset/addcharacters(in:)-7q02
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# addCharacters(in:)

*Instance Method*

Adds to the receiver the characters in a given string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func addCharacters(in aString: String)
```

## Parameters

- `aString`: The characters to add to the receiver.

## Discussion

This method has no effect if `aString` is empty.

## See Also

### Adding and Removing Characters

- [`addCharacters(in:)`](addcharacters(in_)-4ppyw~98d706.md) — Adds to the receiver the characters whose Unicode values are in a given range.
- [`removeCharacters(in:)`](removecharacters(in_)-70nqp~e52a77.md) — Removes from the receiver the characters whose Unicode values are in a given range.
- [`removeCharacters(in:)`](removecharacters(in_)-762gt~b28494.md) — Removes from the receiver the characters in a given string.
