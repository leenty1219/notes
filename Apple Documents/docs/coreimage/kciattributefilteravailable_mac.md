---
title: "kCIAttributeFilterAvailable_Mac"
path: /documentation/coreimage/kciattributefilteravailable_mac
url: https://developer.apple.com/documentation/coreimage/kciattributefilteravailable_mac
kind: var
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# kCIAttributeFilterAvailable_Mac

*Global Variable*

The macOS version in which the filter first became available.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
let kCIAttributeFilterAvailable_Mac: String
```

## Discussion

The macOS version in which the filter first became available, specified as an [`NSString`](../foundation/nsstring.md) object.

## See Also

### Constants

- [`kCIAttributeFilterName`](kciattributefiltername.md) — The filter name.
- [`kCIAttributeFilterDisplayName`](kciattributefilterdisplayname.md) — The localized version of the filter name that is displayed in the user interface.
- [`kCIAttributeDescription`](kciattributedescription.md) — The localized description of the filter. This description should inform the user what the filter does and be short enough to display in the user interface for the filter. It is not intended to be technically detailed.
- [`kCIAttributeFilterAvailable_iOS`](kciattributefilteravailable_ios.md) — The iOS version in which the filter first became available.
- [`kCIAttributeReferenceDocumentation`](kciattributereferencedocumentation.md) — The localized reference documentation for the filter. The reference should provide developers with technical details.
- [`kCIAttributeFilterCategories`](kciattributefiltercategories.md) — An array of filter category keys that specifies all the categories in which the filter is a member.
- [`kCIAttributeClass`](kciattributeclass.md) — The class name of the filter.
- [`kCIAttributeType`](kciattributetype.md) — The type of an attribute.
- [`kCIAttributeMin`](kciattributemin.md) — The minimum value for a filter parameter, specified as a floating-point value.
- [`kCIAttributeMax`](kciattributemax.md) — The maximum value for a filter parameter, specified as a floating-point value.
- [`kCIAttributeSliderMin`](kciattributeslidermin.md) — The minimum value, specified as a floating-point value, to use for a slider that controls input values for a filter parameter.
- [`kCIAttributeSliderMax`](kciattributeslidermax.md) — The maximum value, specified as a floating-point value, to use for a slider that controls input values for a filter parameter.
- [`kCIAttributeDefault`](kciattributedefault.md) — The default value, specified as a floating-point value, for a filter parameter.
- [`kCIAttributeIdentity`](kciattributeidentity.md) — If supplied as a value for a parameter, the parameter has no effect on the input image.
- [`kCIAttributeName`](kciattributename.md) — The name of the attribute.
