---
title: "attributes(at:effectiveRange:)"
path: /documentation/foundation/nsattributedstring/attributes(at:effectiverange:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/attributes(at:effectiverange:)
kind: method
module: Foundation
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# attributes(at:effectiveRange:)

*Instance Method*

Returns the attributes for the character at the specified index.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func attributes(at location: Int, effectiveRange range: NSRangePointer?) -> [NSAttributedString.Key : Any]
```

## Parameters

- `location`: The index for which to return attributes. This value must lie within the bounds of the receiver.
- `range`: Upon return, the range over which the attributes and values are the same as those at `index`. This range isn’t necessarily the maximum range covered, and its extent is implementation-dependent. If you need the maximum range, use [`attributes(at:longestEffectiveRange:in:)`](attributes(at_longesteffectiverange_in_)~1fe231.md). If you don’t need this value, pass `NULL`.

## Return Value

The attributes for the character at `index`.

## Discussion

Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if `index` lies beyond the end of the receiver’s characters.

For a list of possible attributes, see [`NSAttributedString.Key`](key.md).

## See Also

### Getting attributes for a range of text

- [`attributes(at:longestEffectiveRange:in:)`](attributes(at_longesteffectiverange_in_)~1fe231.md) — Returns the attributes for the character at the specified index and, by reference, the range where the attributes apply.
- [`attribute(_:at:effectiveRange:)`](attribute(__at_effectiverange_)~fb81ce.md) — Returns the value for an attribute with the specified name of the character at the specified index and, by reference, the range where the attribute applies.
- [`attribute(_:at:longestEffectiveRange:in:)`](attribute(__at_longesteffectiverange_in_)~d9abde.md) — Returns the value for the attribute with the specified name of the character at the specified index and, by reference, the range where the attribute applies.
- [`enumerateAttribute(_:in:options:using:)`](enumerateattribute(__in_options_using_)~e7c481.md) — Executes the specified closure or block for each range of a particular attribute in the attributed string.
- [`enumerateAttributes(in:options:using:)`](enumerateattributes(in_options_using_)~3fd211.md) — Executes the specified closure or block for each range of attributes in the attributed string.
- [`NSAttributedString.EnumerationOptions`](enumerationoptions.md) — Options for enumerating attributes.
