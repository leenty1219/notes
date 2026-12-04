---
title: "CFAttributedStringSetAttribute(_:_:_:_:)"
path: /documentation/corefoundation/cfattributedstringsetattribute(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfattributedstringsetattribute(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFAttributedStringSetAttribute(_:_:_:_:)

*Function*

Sets the value of a single attribute over the specified range.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFAttributedStringSetAttribute(_ aStr: CFMutableAttributedString!, _ range: CFRange, _ attrName: CFString!, _ value: CFTypeRef!)
```

## Parameters

- `aStr`: The mutable attributed string to modify.
- `range`: The range of `aStr` over to which the new attributes apply. `range` must not exceed the bounds of `aStr`.
- `attrName`: The name of the attribute whose value to set.
- `value`: The value of the attribute `attrName` to apply over `range`. This value may not be `NULL`. If you want to remove an attribute, use [`CFAttributedStringRemoveAttribute(_:_:_:)`](cfattributedstringremoveattribute(______)~29ac09.md).

## See Also

### Modifying a CFMutableAttributedString

- [`CFAttributedStringBeginEditing(_:)`](cfattributedstringbeginediting(__)~a12eb4.md) — Defers internal consistency-checking and coalescing for a mutable attributed string.
- [`CFAttributedStringEndEditing(_:)`](cfattributedstringendediting(__)~79d751.md) — Re-enables internal consistency-checking and coalescing for a mutable attributed string.
- [`CFAttributedStringGetMutableString(_:)`](cfattributedstringgetmutablestring(__)~e278a3.md) — Gets as a mutable string the string for an attributed string.
- [`CFAttributedStringRemoveAttribute(_:_:_:)`](cfattributedstringremoveattribute(______)~29ac09.md) — Removes the value of a single attribute over a specified range.
- [`CFAttributedStringReplaceString(_:_:_:)`](cfattributedstringreplacestring(______)~66854b.md) — Modifies the string of an attributed string.
- [`CFAttributedStringReplaceAttributedString(_:_:_:)`](cfattributedstringreplaceattributedstring(______)~0dae1b.md) — Replaces the attributed substring over a range with another attributed string.
- [`CFAttributedStringSetAttributes(_:_:_:_:)`](cfattributedstringsetattributes(________)~78af7a.md) — Sets the value of attributes of a mutable attributed string over a specified range.
