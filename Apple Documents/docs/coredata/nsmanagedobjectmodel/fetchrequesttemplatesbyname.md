---
title: "fetchRequestTemplatesByName"
path: /documentation/coredata/nsmanagedobjectmodel/fetchrequesttemplatesbyname
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectmodel/fetchrequesttemplatesbyname
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# fetchRequestTemplatesByName

*Instance Property*

A dictionary of the receiver’s fetch request templates, keyed by name.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var fetchRequestTemplatesByName: [String : NSFetchRequest<any NSFetchRequestResult>] { get }
```

## Discussion

If the template contains a predicate with substitution variables, you should instead use [`fetchRequestFromTemplate(withName:substitutionVariables:)`](fetchrequestfromtemplate(withname_substitutionvariables_)~d7cfa1.md) to create a new fetch request.

## See Also

### Manipulating fetch request templates

- [`fetchRequestTemplate(forName:)`](fetchrequesttemplate(forname_)~c41d59.md) — Returns the fetch request with a specified name.
- [`fetchRequestFromTemplate(withName:substitutionVariables:)`](fetchrequestfromtemplate(withname_substitutionvariables_)~d7cfa1.md) — Returns a copy of the fetch request template with the variables substituted by values from the substitutions dictionary.
- [`setFetchRequestTemplate(_:forName:)`](setfetchrequesttemplate(__forname_)~a67b70.md) — Associates the specified fetch request with the receiver using the given name.
