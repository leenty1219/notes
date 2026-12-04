---
title: "CFAttributedStringGetAttributesAndLongestEffectiveRange(_:_:_:_:)"
path: /documentation/corefoundation/cfattributedstringgetattributesandlongesteffectiverange(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfattributedstringgetattributesandlongesteffectiverange(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFAttributedStringGetAttributesAndLongestEffectiveRange(_:_:_:_:)

*Function*

Returns the attributes of an attributed string at a specified location.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFAttributedStringGetAttributesAndLongestEffectiveRange(_ aStr: CFAttributedString!, _ loc: CFIndex, _ inRange: CFRange, _ longestEffectiveRange: UnsafeMutablePointer<CFRange>!) -> CFDictionary!
```

## Parameters

- `aStr`: The attributed string to examine.
- `loc`: The location in `str` at which to determine the attributes. `loc` must not exceed the bounds of `str`.
- `inRange`: The range in `str` within to find the longest effective range of the attributes at `loc`. `inRange` must not exceed the bounds of `str`.
- `longestEffectiveRange`: If  not `NULL`, upon return contains the maximal range within `inRange` over which the exact same set of attributes apply. The returned range is clipped to `inRange`.

## Return Value

A dictionary that contains the attributes of `str` at the specified location. Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## See Also

### Accessing Attributes

- [`CFAttributedStringGetAttribute(_:_:_:_:)`](cfattributedstringgetattribute(________)~0cbb4f.md) — Returns the value of a given attribute of an attributed string at a specified location.
- [`CFAttributedStringGetAttributes(_:_:_:)`](cfattributedstringgetattributes(______)~80e498.md) — Returns the attributes of an attributed string at a specified location.
- [`CFAttributedStringGetAttributeAndLongestEffectiveRange(_:_:_:_:_:)`](cfattributedstringgetattributeandlongesteffectiverange(__________)~715411.md) — Returns the value of a given attribute of an attributed string at a specified location.
