---
title: "sections"
path: /documentation/coredata/nsfetchedresultscontroller/sections
url: https://developer.apple.com/documentation/coredata/nsfetchedresultscontroller/sections
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# sections

*Instance Property*

The sections for the fetch results.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var sections: [any NSFetchedResultsSectionInfo]? { get }
```

## Discussion

The objects in the sections array implement the [`NSFetchedResultsSectionInfo`](../nsfetchedresultssectioninfo.md) protocol.

You typically use the sections array when implementing `UITableViewDataSource` methods, such as [`numberOfSections(in:)`](../../uikit/uitableviewdatasource/numberofsections(in_)~d89548.md) and [`tableView(_:titleForHeaderInSection:)`](../../uikit/uitableviewdatasource/tableview(__titleforheaderinsection_)~6d9bc4.md).

## See Also

### Querying Section Information

- [`section(forSectionIndexTitle:at:)`](section(forsectionindextitle_at_)~d1f692.md) — Returns the section number for a given section title and index in the section index.
