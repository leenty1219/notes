---
title: "property_copyAttributeList(_:_:)"
path: /documentation/objectivec/property_copyattributelist(_:_:)
url: https://developer.apple.com/documentation/objectivec/property_copyattributelist(_:_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# property_copyAttributeList(_:_:)

*Function*

Returns an array of property attributes for a given property.

**Availability:** iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func property_copyAttributeList(_ property: objc_property_t, _ outCount: UnsafeMutablePointer<UInt32>?) -> UnsafeMutablePointer<objc_property_attribute_t>?
```

## Parameters

- `property`: The property whose attributes you want to copy.
- `outCount`: The number of attributes returned in the array.

## Return Value

An array of property attributes. You must free the array with `free()`.

## See Also

### Working with Properties

- [`property_getName(_:)`](property_getname(__)~e78bf0.md) — Returns the name of a property.
- [`property_getAttributes(_:)`](property_getattributes(__)~d60449.md) — Returns the attribute string of a property.
- [`property_copyAttributeValue(_:_:)`](property_copyattributevalue(____)~3ce08a.md) — Returns the value of a property attribute given the attribute name.
