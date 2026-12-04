---
title: "setFetchRequestTemplate(_:forName:)"
path: /documentation/coredata/nsmanagedobjectmodel/setfetchrequesttemplate(_:forname:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectmodel/setfetchrequesttemplate(_:forname:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# setFetchRequestTemplate(_:forName:)

*Instance Method*

Associates the specified fetch request with the receiver using the given name.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func setFetchRequestTemplate(_ fetchRequestTemplate: NSFetchRequest<any NSFetchRequestResult>?, forName name: String)
```

## Parameters

- `fetchRequestTemplate`: A fetch request, typically containing predicates with variables for substitution.
- `name`: A string that specifies the name of the fetch request template.

## Discussion

For more details on using this method, see [Creating Predicates](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Predicates/Articles/pCreating.html#//apple_ref/doc/uid/TP40001793).

### Special Considerations

This method raises an exception if the receiver has been used by an object graph manager.

## See Also

### Manipulating fetch request templates

- [`fetchRequestTemplatesByName`](fetchrequesttemplatesbyname.md) — A dictionary of the receiver’s fetch request templates, keyed by name.
- [`fetchRequestTemplate(forName:)`](fetchrequesttemplate(forname_)~c41d59.md) — Returns the fetch request with a specified name.
- [`fetchRequestFromTemplate(withName:substitutionVariables:)`](fetchrequestfromtemplate(withname_substitutionvariables_)~d7cfa1.md) — Returns a copy of the fetch request template with the variables substituted by values from the substitutions dictionary.
