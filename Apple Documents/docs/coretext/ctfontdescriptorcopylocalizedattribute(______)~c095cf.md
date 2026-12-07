---
title: "CTFontDescriptorCopyLocalizedAttribute(_:_:_:)"
path: /documentation/coretext/ctfontdescriptorcopylocalizedattribute(_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontdescriptorcopylocalizedattribute(_:_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontDescriptorCopyLocalizedAttribute(_:_:_:)

*Function*

Returns a localized value for the requested attribute, if available.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontDescriptorCopyLocalizedAttribute(_ descriptor: CTFontDescriptor, _ attribute: CFString, _ language: UnsafeMutablePointer<Unmanaged<CFString>?>?) -> CFTypeRef?
```

## Parameters

- `descriptor`: The font descriptor.
- `attribute`: The requested font attribute.
- `language`: On output, contains a reference to the matched language. The language identifier will conform to the RFC 3066bis standard.

## Return Value

A retained reference to a localized attribute based on the global language list.

## Discussion

This function passes back the matched language in `language`. If localization is not possible for the attribute, the behavior matches the value returned from [`CTFontDescriptorCopyAttribute(_:_:)`](ctfontdescriptorcopyattribute(____)~bc6d44.md). Generally, localization of attributes is applicable to name attributes of only a normalized font descriptor.

## See Also

### Getting Attributes

- [`CTFontDescriptorCopyAttributes(_:)`](ctfontdescriptorcopyattributes(__)~cf992b.md) — Returns the attributes dictionary of the font descriptor.
- [`CTFontDescriptorCopyAttribute(_:_:)`](ctfontdescriptorcopyattribute(____)~bc6d44.md) — Returns the value associated with an arbitrary attribute.
