---
title: "CFAttributedStringGetAttribute(_:_:_:_:)"
path: /documentation/corefoundation/cfattributedstringgetattribute(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfattributedstringgetattribute(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFAttributedStringGetAttribute(_:_:_:_:)

*Function*

Returns the value of a given attribute of an attributed string at a specified location.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFAttributedStringGetAttribute(_ aStr: CFAttributedString!, _ loc: CFIndex, _ attrName: CFString!, _ effectiveRange: UnsafeMutablePointer<CFRange>!) -> CFTypeRef!
```

## Parameters

- `aStr`: The attributed string to examine.
- `loc`: The location in `str` at which to determine the attributes. `loc` must not exceed the bounds of `str`.
- `attrName`: The name of the attribute whose value you want to determine.
- `effectiveRange`: If not `NULL`, upon return contains a range including `loc` over which exactly the same set of attributes apply as at `loc`.

## Return Value

The value of the specified attribute at the specified location in `str`. Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## Discussion

For performance reasons, a range returned in `effectiveRange` is not necessarily the maximal range. If you need the maximum range, you should use [`CFAttributedStringGetAttributeAndLongestEffectiveRange(_:_:_:_:_:)`](cfattributedstringgetattributeandlongesteffectiverange(__________)~715411.md).

## See Also

### Accessing Attributes

- [`CFAttributedStringGetAttributes(_:_:_:)`](cfattributedstringgetattributes(______)~80e498.md) — Returns the attributes of an attributed string at a specified location.
- [`CFAttributedStringGetAttributeAndLongestEffectiveRange(_:_:_:_:_:)`](cfattributedstringgetattributeandlongesteffectiverange(__________)~715411.md) — Returns the value of a given attribute of an attributed string at a specified location.
- [`CFAttributedStringGetAttributesAndLongestEffectiveRange(_:_:_:_:)`](cfattributedstringgetattributesandlongesteffectiverange(________)~064add.md) — Returns the attributes of an attributed string at a specified location.
