---
title: "filterNames(inCategory:)"
path: /documentation/coreimage/cifilter-swift.class/filternames(incategory:)
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/filternames(incategory:)
kind: method
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# filterNames(inCategory:)

*Type Method*

Returns an array of all published filter names in the specified category.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
class func filterNames(inCategory category: String?) -> [String]
```

## Parameters

- `category`: A string object that specifies one of the filter categories defined in [Filter Category Keys](../filter-category-keys.md).

## Return Value

An array that contains all published names of the filter in a category.

## See Also

### Accessing registered filters

- [`filterNames(inCategories:)`](filternames(incategories_)~6e9842.md) — Returns an array of all published filter names that match all the specified categories.
