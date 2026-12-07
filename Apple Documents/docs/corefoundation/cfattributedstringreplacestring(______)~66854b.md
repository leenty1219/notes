---
title: "CFAttributedStringReplaceString(_:_:_:)"
path: /documentation/corefoundation/cfattributedstringreplacestring(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfattributedstringreplacestring(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFAttributedStringReplaceString(_:_:_:)

*Function*

Modifies the string of an attributed string.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFAttributedStringReplaceString(_ aStr: CFMutableAttributedString!, _ range: CFRange, _ replacement: CFString!)
```

## Parameters

- `aStr`: The mutable attributed string to modify.
- `range`: The range of `aStr` to be modified. `range` must not specify characters outside the bounds of `aStr`.
- `replacement`: The string to replace the existing string in `range`.

## See Also

### Modifying a CFMutableAttributedString

- [`CFAttributedStringBeginEditing(_:)`](cfattributedstringbeginediting(__)~a12eb4.md) — Defers internal consistency-checking and coalescing for a mutable attributed string.
- [`CFAttributedStringEndEditing(_:)`](cfattributedstringendediting(__)~79d751.md) — Re-enables internal consistency-checking and coalescing for a mutable attributed string.
- [`CFAttributedStringGetMutableString(_:)`](cfattributedstringgetmutablestring(__)~e278a3.md) — Gets as a mutable string the string for an attributed string.
- [`CFAttributedStringRemoveAttribute(_:_:_:)`](cfattributedstringremoveattribute(______)~29ac09.md) — Removes the value of a single attribute over a specified range.
- [`CFAttributedStringReplaceAttributedString(_:_:_:)`](cfattributedstringreplaceattributedstring(______)~0dae1b.md) — Replaces the attributed substring over a range with another attributed string.
- [`CFAttributedStringSetAttribute(_:_:_:_:)`](cfattributedstringsetattribute(________)~f9f44d.md) — Sets the value of a single attribute over the specified range.
- [`CFAttributedStringSetAttributes(_:_:_:_:)`](cfattributedstringsetattributes(________)~78af7a.md) — Sets the value of attributes of a mutable attributed string over a specified range.
