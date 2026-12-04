---
title: "sectionIndexTitles"
path: /documentation/coredata/nsfetchedresultscontroller/sectionindextitles
url: https://developer.apple.com/documentation/coredata/nsfetchedresultscontroller/sectionindextitles
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# sectionIndexTitles

*Instance Property*

The array of section index titles.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var sectionIndexTitles: [String] { get }
```

## Discussion

The default implementation returns the array created by calling [`sectionIndexTitle(forSectionName:)`](sectionindextitle(forsectionname_)~038a0f.md) on all the known sections. You should override this method if you want to return a different array for the section index.

### Special Considerations

You only need this method if you use a section index.

## See Also

### Configuring Section Information

- [`sectionIndexTitle(forSectionName:)`](sectionindextitle(forsectionname_)~038a0f.md) — Returns the corresponding section index entry for a given section name.
