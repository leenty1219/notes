---
title: "CFCharacterSetIsSupersetOfSet(_:_:)"
path: /documentation/corefoundation/cfcharactersetissupersetofset(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfcharactersetissupersetofset(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCharacterSetIsSupersetOfSet(_:_:)

*Function*

Reports whether or not a character set is a superset of another set.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCharacterSetIsSupersetOfSet(_ theSet: CFCharacterSet!, _ theOtherset: CFCharacterSet!) -> Bool
```

## Parameters

- `theSet`: The character set to be checked for the membership of `theOtherSet`.
- `theOtherset`: The character set to be checked whether or not it is a subset of `theSet`.

## Return Value

`true` if `theSet` is a superset of `theOtherSet`, otherwise `false`.

## See Also

### Querying Character Sets

- [`CFCharacterSetCreateBitmapRepresentation(_:_:)`](cfcharactersetcreatebitmaprepresentation(____)~825b9c.md) — Creates a new immutable data with the bitmap representation from the given character set.
- [`CFCharacterSetHasMemberInPlane(_:_:)`](cfcharactersethasmemberinplane(____)~fa1add.md) — Reports whether or not a character set contains at least one member character in the specified plane.
- [`CFCharacterSetIsCharacterMember(_:_:)`](cfcharactersetischaractermember(____)~f5c67a.md) — Reports whether or not a given Unicode character is in a character set.
- [`CFCharacterSetIsLongCharacterMember(_:_:)`](cfcharactersetislongcharactermember(____)~93b8b6.md) — Reports whether or not a given UTF-32 character is in a character set.
