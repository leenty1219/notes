---
title: "CTFontDescriptorCopyAttribute(_:_:)"
path: /documentation/coretext/ctfontdescriptorcopyattribute(_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontdescriptorcopyattribute(_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontDescriptorCopyAttribute(_:_:)

*Function*

Returns the value associated with an arbitrary attribute.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontDescriptorCopyAttribute(_ descriptor: CTFontDescriptor, _ attribute: CFString) -> CFTypeRef?
```

## Parameters

- `descriptor`: The font descriptor.
- `attribute`: The requested attribute.

## Return Value

A retained reference to an arbitrary attribute, or `NULL` if the requested attribute is not present.

## Discussion

Refer to Accessing Font Attributes for documentation explaining how each attribute is packaged as a CFType object.

## See Also

### Getting Attributes

- [`CTFontDescriptorCopyAttributes(_:)`](ctfontdescriptorcopyattributes(__)~cf992b.md) — Returns the attributes dictionary of the font descriptor.
- [`CTFontDescriptorCopyLocalizedAttribute(_:_:_:)`](ctfontdescriptorcopylocalizedattribute(______)~c095cf.md) — Returns a localized value for the requested attribute, if available.
