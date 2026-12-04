---
title: "CFCharacterSetIsLongCharacterMember(_:_:)"
path: /documentation/corefoundation/cfcharactersetislongcharactermember(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfcharactersetislongcharactermember(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCharacterSetIsLongCharacterMember(_:_:)

*Function*

Reports whether or not a given UTF-32 character is in a character set.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCharacterSetIsLongCharacterMember(_ theSet: CFCharacterSet!, _ theChar: UTF32Char) -> Bool
```

## Parameters

- `theSet`: The character set to examine.
- `theChar`: The UTF-32 character for which to test against the character set.

## Return Value

`true` if `theSet` contains `theChar`, otherwise `false`.

## See Also

### Querying Character Sets

- [`CFCharacterSetCreateBitmapRepresentation(_:_:)`](cfcharactersetcreatebitmaprepresentation(____)~825b9c.md) — Creates a new immutable data with the bitmap representation from the given character set.
- [`CFCharacterSetHasMemberInPlane(_:_:)`](cfcharactersethasmemberinplane(____)~fa1add.md) — Reports whether or not a character set contains at least one member character in the specified plane.
- [`CFCharacterSetIsCharacterMember(_:_:)`](cfcharactersetischaractermember(____)~f5c67a.md) — Reports whether or not a given Unicode character is in a character set.
- [`CFCharacterSetIsSupersetOfSet(_:_:)`](cfcharactersetissupersetofset(____)~cc6065.md) — Reports whether or not a character set is a superset of another set.
