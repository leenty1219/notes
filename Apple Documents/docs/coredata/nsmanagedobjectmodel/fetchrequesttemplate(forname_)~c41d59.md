---
title: "fetchRequestTemplate(forName:)"
path: /documentation/coredata/nsmanagedobjectmodel/fetchrequesttemplate(forname:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectmodel/fetchrequesttemplate(forname:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# fetchRequestTemplate(forName:)

*Instance Method*

Returns the fetch request with a specified name.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func fetchRequestTemplate(forName name: String) -> NSFetchRequest<any NSFetchRequestResult>?
```

## Parameters

- `name`: A string containing the name of a fetch request template.

## Return Value

The fetch request named `name`.

## Discussion

If the template contains substitution variables, you should instead use [`fetchRequestFromTemplate(withName:substitutionVariables:)`](fetchrequestfromtemplate(withname_substitutionvariables_)~d7cfa1.md) to create a new fetch request.

## See Also

### Manipulating fetch request templates

- [`fetchRequestTemplatesByName`](fetchrequesttemplatesbyname.md) — A dictionary of the receiver’s fetch request templates, keyed by name.
- [`fetchRequestFromTemplate(withName:substitutionVariables:)`](fetchrequestfromtemplate(withname_substitutionvariables_)~d7cfa1.md) — Returns a copy of the fetch request template with the variables substituted by values from the substitutions dictionary.
- [`setFetchRequestTemplate(_:forName:)`](setfetchrequesttemplate(__forname_)~a67b70.md) — Associates the specified fetch request with the receiver using the given name.
