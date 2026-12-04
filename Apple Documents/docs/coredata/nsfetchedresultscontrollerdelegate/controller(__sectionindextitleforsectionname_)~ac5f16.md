---
title: "controller(_:sectionIndexTitleForSectionName:)"
path: /documentation/coredata/nsfetchedresultscontrollerdelegate/controller(_:sectionindextitleforsectionname:)
url: https://developer.apple.com/documentation/coredata/nsfetchedresultscontrollerdelegate/controller(_:sectionindextitleforsectionname:)
kind: method
module: Core Data
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# controller(_:sectionIndexTitleForSectionName:)

*Instance Method*

Returns the name for a given section.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
optional func controller(_ controller: NSFetchedResultsController<any NSFetchRequestResult>, sectionIndexTitleForSectionName sectionName: String) -> String?
```

## Parameters

- `controller`: The fetched results controller that sent the message.
- `sectionName`: The default name of the section.

## Return Value

The string to use as the name for the specified section.

## Discussion

This method does not enable change tracking. It is only needed if a section index is used.

If the delegate doesn’t implement this method, the default implementation returns the capitalized first letter of the section name (see [`sectionIndexTitle(forSectionName:)`](../nsfetchedresultscontroller/sectionindextitle(forsectionname_)~038a0f.md) in `NSFetchedResultsController`).
