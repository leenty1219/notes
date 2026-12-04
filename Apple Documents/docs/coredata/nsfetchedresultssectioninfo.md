---
title: "NSFetchedResultsSectionInfo"
path: /documentation/coredata/nsfetchedresultssectioninfo
url: https://developer.apple.com/documentation/coredata/nsfetchedresultssectioninfo
kind: protocol
module: Core Data
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# NSFetchedResultsSectionInfo

*Protocol*

A protocol that defines the interface for section objects vended by a fetched results controller.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
protocol NSFetchedResultsSectionInfo
```

## Topics

### Accessing Objects

- [`numberOfObjects`](nsfetchedresultssectioninfo/numberofobjects.md) — The number of objects (rows) in the section.
- [`objects`](nsfetchedresultssectioninfo/objects.md) — The array of objects in the section.

### Accessing the Name and Title

- [`name`](nsfetchedresultssectioninfo/name.md) — The name of the section.
- [`indexTitle`](nsfetchedresultssectioninfo/indextitle.md) — The index title of the section.

## See Also

### Responding to Changes

- [`NSFetchedResultsControllerDelegate`](nsfetchedresultscontrollerdelegate.md) — A delegate protocol that describes the methods that the associated fetched results controller calls when the fetch results change.
- [`NSFetchRequestResultType`](nsfetchrequestresulttype.md) — Constants that specify the possible result types a fetch request can return.
- [`NSFetchedResultsChangeType`](nsfetchedresultschangetype.md) — Constants that specify the possible types of changes that are reported.
