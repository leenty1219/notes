---
title: "property_getAttributes(_:)"
path: /documentation/objectivec/property_getattributes(_:)
url: https://developer.apple.com/documentation/objectivec/property_getattributes(_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# property_getAttributes(_:)

*Function*

Returns the attribute string of a property.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func property_getAttributes(_ property: objc_property_t) -> UnsafePointer<CChar>?
```

## Return Value

A C string containing the property’s attributes.

## Discussion

The format of the attribute string is described in [Declared Properties](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ObjCRuntimeGuide/Articles/ocrtPropertyIntrospection.html#//apple_ref/doc/uid/TP40008048-CH101) in [Objective-C Runtime Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ObjCRuntimeGuide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40008048).

## See Also

### Working with Properties

- [`property_getName(_:)`](property_getname(__)~e78bf0.md) — Returns the name of a property.
- [`property_copyAttributeValue(_:_:)`](property_copyattributevalue(____)~3ce08a.md) — Returns the value of a property attribute given the attribute name.
- [`property_copyAttributeList(_:_:)`](property_copyattributelist(____)~6c1557.md) — Returns an array of property attributes for a given property.
