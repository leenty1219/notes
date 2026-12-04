---
title: "addCharacters(in:)"
path: /documentation/foundation/nsmutablecharacterset/addcharacters(in:)-4ppyw
url: https://developer.apple.com/documentation/foundation/nsmutablecharacterset/addcharacters(in:)-4ppyw
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# addCharacters(in:)

*Instance Method*

Adds to the receiver the characters whose Unicode values are in a given range.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func addCharacters(in aRange: NSRange)
```

## Parameters

- `aRange`: The range of characters to add. `aRange.location` is the value of the first character to add; `aRange.location + aRange.length – 1` is the value of the last. If `aRange.length` is `0`, this method has no effect.

## Discussion

This code excerpt adds to a character set the lowercase English alphabetic characters:

```objc
NSMutableCharacterSet *aCharacterSet = [[NSMutableCharacterSet alloc] init];
NSRange lcEnglishRange;
 
lcEnglishRange.location = (unsigned int)'a';
lcEnglishRange.length = 26;
[aCharacterSet addCharactersInRange:lcEnglishRange];
```

## See Also

### Related Documentation

- [String Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Strings/introStrings.html#//apple_ref/doc/uid/10000035i)

### Adding and Removing Characters

- [`removeCharacters(in:)`](removecharacters(in_)-70nqp~e52a77.md) — Removes from the receiver the characters whose Unicode values are in a given range.
- [`addCharacters(in:)`](addcharacters(in_)-7q02~59a706.md) — Adds to the receiver the characters in a given string.
- [`removeCharacters(in:)`](removecharacters(in_)-762gt~b28494.md) — Removes from the receiver the characters in a given string.
