---
title: "localizedName(forFilterName:)"
path: /documentation/coreimage/cifilter-swift.class/localizedname(forfiltername:)
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/localizedname(forfiltername:)
kind: method
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# localizedName(forFilterName:)

*Type Method*

Returns the localized name for the specified filter name.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```swift
class func localizedName(forFilterName filterName: String) -> String?
```

## Parameters

- `filterName`: A filter name.

## Return Value

The localized name for the filter.

## See Also

### Getting localized information for registered filters

- [`localizedName(forCategory:)`](localizedname(forcategory_)~5fa685.md) — Returns  the localized name for the specified filter category.
- [`localizedDescription(forFilterName:)`](localizeddescription(forfiltername_)~b2b569.md) — Returns the localized description of a filter for display in the user interface.
- [`localizedReferenceDocumentation(forFilterName:)`](localizedreferencedocumentation(forfiltername_)~0808fd.md) — Returns the location of the localized reference documentation that describes the filter.
