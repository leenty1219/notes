---
title: "CFAttributedStringBeginEditing(_:)"
path: /documentation/corefoundation/cfattributedstringbeginediting(_:)
url: https://developer.apple.com/documentation/corefoundation/cfattributedstringbeginediting(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFAttributedStringBeginEditing(_:)

*Function*

Defers internal consistency-checking and coalescing for a mutable attributed string.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFAttributedStringBeginEditing(_ aStr: CFMutableAttributedString!)
```

## Parameters

- `aStr`: A mutable attributed string that is to be edited.

## Discussion

Defers internal consistency-checking and coalescing for a mutable attributed string. You must balance a call to this function with a corresponding [`CFAttributedStringEndEditing(_:)`](cfattributedstringendediting(__)~79d751.md).

## See Also

### Modifying a CFMutableAttributedString

- [`CFAttributedStringEndEditing(_:)`](cfattributedstringendediting(__)~79d751.md) — Re-enables internal consistency-checking and coalescing for a mutable attributed string.
- [`CFAttributedStringGetMutableString(_:)`](cfattributedstringgetmutablestring(__)~e278a3.md) — Gets as a mutable string the string for an attributed string.
- [`CFAttributedStringRemoveAttribute(_:_:_:)`](cfattributedstringremoveattribute(______)~29ac09.md) — Removes the value of a single attribute over a specified range.
- [`CFAttributedStringReplaceString(_:_:_:)`](cfattributedstringreplacestring(______)~66854b.md) — Modifies the string of an attributed string.
- [`CFAttributedStringReplaceAttributedString(_:_:_:)`](cfattributedstringreplaceattributedstring(______)~0dae1b.md) — Replaces the attributed substring over a range with another attributed string.
- [`CFAttributedStringSetAttribute(_:_:_:_:)`](cfattributedstringsetattribute(________)~f9f44d.md) — Sets the value of a single attribute over the specified range.
- [`CFAttributedStringSetAttributes(_:_:_:_:)`](cfattributedstringsetattributes(________)~78af7a.md) — Sets the value of attributes of a mutable attributed string over a specified range.
