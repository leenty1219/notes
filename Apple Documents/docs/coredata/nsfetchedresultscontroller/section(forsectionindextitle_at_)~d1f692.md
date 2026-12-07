---
title: "section(forSectionIndexTitle:at:)"
path: /documentation/coredata/nsfetchedresultscontroller/section(forsectionindextitle:at:)
url: https://developer.apple.com/documentation/coredata/nsfetchedresultscontroller/section(forsectionindextitle:at:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# section(forSectionIndexTitle:at:)

*Instance Method*

Returns the section number for a given section title and index in the section index.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func section(forSectionIndexTitle title: String, at sectionIndex: Int) -> Int
```

## Parameters

- `title`: The title of a section
- `sectionIndex`: The index of a section.

## Return Value

The section number for the given section title and index in the section index

## Discussion

You would typically call this method when executing `UITableViewDataSource`’s [`tableView(_:sectionForSectionIndexTitle:at:)`](../../uikit/uitableviewdatasource/tableview(__sectionforsectionindextitle_at_)~685325.md) method.

## See Also

### Querying Section Information

- [`sections`](sections.md) — The sections for the fetch results.
