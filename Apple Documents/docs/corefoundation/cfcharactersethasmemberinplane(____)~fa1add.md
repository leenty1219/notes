---
title: "CFCharacterSetHasMemberInPlane(_:_:)"
path: /documentation/corefoundation/cfcharactersethasmemberinplane(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfcharactersethasmemberinplane(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCharacterSetHasMemberInPlane(_:_:)

*Function*

Reports whether or not a character set contains at least one member character in the specified plane.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCharacterSetHasMemberInPlane(_ theSet: CFCharacterSet!, _ thePlane: CFIndex) -> Bool
```

## Parameters

- `theSet`: The character set to examine.
- `thePlane`: The plane number to be checked for the membership. The valid value range is from 0 to 16. If the value is outside of the valid plane number range, the behavior is undefined.

## Return Value

`true` if at least one member character is in the specified plane, otherwise `false`.

## See Also

### Querying Character Sets

- [`CFCharacterSetCreateBitmapRepresentation(_:_:)`](cfcharactersetcreatebitmaprepresentation(____)~825b9c.md) — Creates a new immutable data with the bitmap representation from the given character set.
- [`CFCharacterSetIsCharacterMember(_:_:)`](cfcharactersetischaractermember(____)~f5c67a.md) — Reports whether or not a given Unicode character is in a character set.
- [`CFCharacterSetIsLongCharacterMember(_:_:)`](cfcharactersetislongcharactermember(____)~93b8b6.md) — Reports whether or not a given UTF-32 character is in a character set.
- [`CFCharacterSetIsSupersetOfSet(_:_:)`](cfcharactersetissupersetofset(____)~cc6065.md) — Reports whether or not a character set is a superset of another set.
