---
title: "CTFontDescriptorCopyAttributes(_:)"
path: /documentation/coretext/ctfontdescriptorcopyattributes(_:)
url: https://developer.apple.com/documentation/coretext/ctfontdescriptorcopyattributes(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontDescriptorCopyAttributes(_:)

*Function*

Returns the attributes dictionary of the font descriptor.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontDescriptorCopyAttributes(_ descriptor: CTFontDescriptor) -> CFDictionary
```

## Parameters

- `descriptor`: The font descriptor.

## Return Value

The font descriptor attributes dictionary. This dictionary contains the minimum number of attributes to specify fully this particular font descriptor.

## See Also

### Getting Attributes

- [`CTFontDescriptorCopyAttribute(_:_:)`](ctfontdescriptorcopyattribute(____)~bc6d44.md) — Returns the value associated with an arbitrary attribute.
- [`CTFontDescriptorCopyLocalizedAttribute(_:_:_:)`](ctfontdescriptorcopylocalizedattribute(______)~c095cf.md) — Returns a localized value for the requested attribute, if available.
