---
title: "localizedDescription(forFilterName:)"
path: /documentation/coreimage/cifilter-swift.class/localizeddescription(forfiltername:)
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/localizeddescription(forfiltername:)
kind: method
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# localizedDescription(forFilterName:)

*Type Method*

Returns the localized description of a filter for display in the user interface.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```swift
class func localizedDescription(forFilterName filterName: String) -> String?
```

## Parameters

- `filterName`: The filter name.

## Return Value

The localized description of the filter.

## See Also

### Getting localized information for registered filters

- [`localizedName(forFilterName:)`](localizedname(forfiltername_)~9bfe5f.md) — Returns the localized name for the specified filter name.
- [`localizedName(forCategory:)`](localizedname(forcategory_)~5fa685.md) — Returns  the localized name for the specified filter category.
- [`localizedReferenceDocumentation(forFilterName:)`](localizedreferencedocumentation(forfiltername_)~0808fd.md) — Returns the location of the localized reference documentation that describes the filter.
