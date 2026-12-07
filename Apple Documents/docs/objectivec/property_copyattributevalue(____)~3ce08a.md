---
title: "property_copyAttributeValue(_:_:)"
path: /documentation/objectivec/property_copyattributevalue(_:_:)
url: https://developer.apple.com/documentation/objectivec/property_copyattributevalue(_:_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# property_copyAttributeValue(_:_:)

*Function*

Returns the value of a property attribute given the attribute name.

**Availability:** iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func property_copyAttributeValue(_ property: objc_property_t, _ attributeName: UnsafePointer<CChar>) -> UnsafeMutablePointer<CChar>?
```

## Parameters

- `property`: The property whose value you are interested in.
- `attributeName`: A C string representing the name of the attribute.

## Return Value

The value string of the `attributeName` attribute, if one exists in `property`; otherwise, `nil`. You must free the returned value string with `free()`.

## See Also

### Working with Properties

- [`property_getName(_:)`](property_getname(__)~e78bf0.md) — Returns the name of a property.
- [`property_getAttributes(_:)`](property_getattributes(__)~d60449.md) — Returns the attribute string of a property.
- [`property_copyAttributeList(_:_:)`](property_copyattributelist(____)~6c1557.md) — Returns an array of property attributes for a given property.
