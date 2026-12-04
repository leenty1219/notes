---
title: "attributes(at:longestEffectiveRange:in:)"
path: /documentation/foundation/nsattributedstring/attributes(at:longesteffectiverange:in:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/attributes(at:longesteffectiverange:in:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# attributes(at:longestEffectiveRange:in:)

*Instance Method*

Returns the attributes for the character at the specified index and, by reference, the range where the attributes apply.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func attributes(at location: Int, longestEffectiveRange range: NSRangePointer?, in rangeLimit: NSRange) -> [NSAttributedString.Key : Any]
```

## Parameters

- `location`: The index for which to return attributes. This value must not exceed the bounds of the receiver.
- `range`: If non-`NULL`, upon return contains the maximum range over which the attributes and values are the same as those at `index`, clipped to `rangeLimit`.
- `rangeLimit`: The range over which to search for continuous presence of the attributes at `index`. This value must not exceed the bounds of the receiver.

## Discussion

Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if `index` or any part of `rangeLimit` lies beyond the end of the receiver’s characters.

If you don’t need the range information, it’s far more efficient to use the [`attributes(at:effectiveRange:)`](attributes(at_effectiverange_)~08abd0.md) method to retrieve the attribute value.

For a list of possible attributes, see [`NSAttributedString.Key`](key.md).

## See Also

### Getting attributes for a range of text

- [`attributes(at:effectiveRange:)`](attributes(at_effectiverange_)~08abd0.md) — Returns the attributes for the character at the specified index.
- [`attribute(_:at:effectiveRange:)`](attribute(__at_effectiverange_)~fb81ce.md) — Returns the value for an attribute with the specified name of the character at the specified index and, by reference, the range where the attribute applies.
- [`attribute(_:at:longestEffectiveRange:in:)`](attribute(__at_longesteffectiverange_in_)~d9abde.md) — Returns the value for the attribute with the specified name of the character at the specified index and, by reference, the range where the attribute applies.
- [`enumerateAttribute(_:in:options:using:)`](enumerateattribute(__in_options_using_)~e7c481.md) — Executes the specified closure or block for each range of a particular attribute in the attributed string.
- [`enumerateAttributes(in:options:using:)`](enumerateattributes(in_options_using_)~3fd211.md) — Executes the specified closure or block for each range of attributes in the attributed string.
- [`NSAttributedString.EnumerationOptions`](enumerationoptions.md) — Options for enumerating attributes.
