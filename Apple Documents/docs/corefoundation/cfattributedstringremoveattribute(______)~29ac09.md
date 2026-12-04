---
title: "CFAttributedStringRemoveAttribute(_:_:_:)"
path: /documentation/corefoundation/cfattributedstringremoveattribute(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfattributedstringremoveattribute(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFAttributedStringRemoveAttribute(_:_:_:)

*Function*

Removes the value of a single attribute over a specified range.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFAttributedStringRemoveAttribute(_ aStr: CFMutableAttributedString!, _ range: CFRange, _ attrName: CFString!)
```

## Parameters

- `aStr`: The mutable attributed string to modify.
- `range`: The range of `aStr` from which to remove the specified attribute. `range` must not exceed the bounds of `aStr`.
- `attrName`: The name of the attribute to remove.

## Discussion

It is *not* an error of the specified attribute does not exist over the given range.

## See Also

### Modifying a CFMutableAttributedString

- [`CFAttributedStringBeginEditing(_:)`](cfattributedstringbeginediting(__)~a12eb4.md) — Defers internal consistency-checking and coalescing for a mutable attributed string.
- [`CFAttributedStringEndEditing(_:)`](cfattributedstringendediting(__)~79d751.md) — Re-enables internal consistency-checking and coalescing for a mutable attributed string.
- [`CFAttributedStringGetMutableString(_:)`](cfattributedstringgetmutablestring(__)~e278a3.md) — Gets as a mutable string the string for an attributed string.
- [`CFAttributedStringReplaceString(_:_:_:)`](cfattributedstringreplacestring(______)~66854b.md) — Modifies the string of an attributed string.
- [`CFAttributedStringReplaceAttributedString(_:_:_:)`](cfattributedstringreplaceattributedstring(______)~0dae1b.md) — Replaces the attributed substring over a range with another attributed string.
- [`CFAttributedStringSetAttribute(_:_:_:_:)`](cfattributedstringsetattribute(________)~f9f44d.md) — Sets the value of a single attribute over the specified range.
- [`CFAttributedStringSetAttributes(_:_:_:_:)`](cfattributedstringsetattributes(________)~78af7a.md) — Sets the value of attributes of a mutable attributed string over a specified range.
