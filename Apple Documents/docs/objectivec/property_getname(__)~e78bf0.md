---
title: "property_getName(_:)"
path: /documentation/objectivec/property_getname(_:)
url: https://developer.apple.com/documentation/objectivec/property_getname(_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# property_getName(_:)

*Function*

Returns the name of a property.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func property_getName(_ property: objc_property_t) -> UnsafePointer<CChar>
```

## Return Value

A C string containing the property’s name.

## See Also

### Working with Properties

- [`property_getAttributes(_:)`](property_getattributes(__)~d60449.md) — Returns the attribute string of a property.
- [`property_copyAttributeValue(_:_:)`](property_copyattributevalue(____)~3ce08a.md) — Returns the value of a property attribute given the attribute name.
- [`property_copyAttributeList(_:_:)`](property_copyattributelist(____)~6c1557.md) — Returns an array of property attributes for a given property.
