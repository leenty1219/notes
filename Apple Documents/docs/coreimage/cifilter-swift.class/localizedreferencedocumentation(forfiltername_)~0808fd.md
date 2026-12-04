---
title: "localizedReferenceDocumentation(forFilterName:)"
path: /documentation/coreimage/cifilter-swift.class/localizedreferencedocumentation(forfiltername:)
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/localizedreferencedocumentation(forfiltername:)
kind: method
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# localizedReferenceDocumentation(forFilterName:)

*Type Method*

Returns the location of the localized reference documentation that describes the filter.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```swift
class func localizedReferenceDocumentation(forFilterName filterName: String) -> URL?
```

## Parameters

- `filterName`: The filter name.

## Return Value

A URL that specifies the location of the localized documentation, or `nil` if the filter does not provide localized reference documentation.

## Discussion

The URL can be a local file or a remote document on a web server. Because filters created prior to OS X v10.5 could return `nil`, you should be make sure that your code handles this case gracefully.

## See Also

### Getting localized information for registered filters

- [`localizedName(forFilterName:)`](localizedname(forfiltername_)~9bfe5f.md) — Returns the localized name for the specified filter name.
- [`localizedName(forCategory:)`](localizedname(forcategory_)~5fa685.md) — Returns  the localized name for the specified filter category.
- [`localizedDescription(forFilterName:)`](localizeddescription(forfiltername_)~b2b569.md) — Returns the localized description of a filter for display in the user interface.
