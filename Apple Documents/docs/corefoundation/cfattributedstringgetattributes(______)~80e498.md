---
title: "CFAttributedStringGetAttributes(_:_:_:)"
path: /documentation/corefoundation/cfattributedstringgetattributes(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfattributedstringgetattributes(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFAttributedStringGetAttributes(_:_:_:)

*Function*

Returns the attributes of an attributed string at a specified location.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFAttributedStringGetAttributes(_ aStr: CFAttributedString!, _ loc: CFIndex, _ effectiveRange: UnsafeMutablePointer<CFRange>!) -> CFDictionary!
```

## Parameters

- `aStr`: The attributed string to examine.
- `loc`: The location in `str` at which to determine the attributes. `loc` must not exceed the bounds of `str`.
- `effectiveRange`: If not `NULL`, upon return contains a range including `loc` over which exactly the same set of attributes apply as at `loc`.

## Return Value

A dictionary that contains the attributes of `str` at the specified location. Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## Discussion

For performance reasons, a range returned in `effectiveRange` is not necessarily the maximal range. If you need the maximum range, you should use [`CFAttributedStringGetAttributesAndLongestEffectiveRange(_:_:_:_:)`](cfattributedstringgetattributesandlongesteffectiverange(________)~064add.md).

Note that the returned attribute dictionary might change in unpredictable ways if the attributed string is edited after this call. If you want to preserve the state of the dictionary, you should make an actual copy of it rather than just retaining it. In addition, you should make no assumptions about the relationship of the actual dictionary returned by this call and the dictionary originally used to set the attributes, other than the fact that the values stored in the dictionaries will be identical (that is, `==`) to those originally specified.

## See Also

### Accessing Attributes

- [`CFAttributedStringGetAttribute(_:_:_:_:)`](cfattributedstringgetattribute(________)~0cbb4f.md) — Returns the value of a given attribute of an attributed string at a specified location.
- [`CFAttributedStringGetAttributeAndLongestEffectiveRange(_:_:_:_:_:)`](cfattributedstringgetattributeandlongesteffectiverange(__________)~715411.md) — Returns the value of a given attribute of an attributed string at a specified location.
- [`CFAttributedStringGetAttributesAndLongestEffectiveRange(_:_:_:_:)`](cfattributedstringgetattributesandlongesteffectiverange(________)~064add.md) — Returns the attributes of an attributed string at a specified location.
