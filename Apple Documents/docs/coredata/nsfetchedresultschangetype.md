---
title: "NSFetchedResultsChangeType"
path: /documentation/coredata/nsfetchedresultschangetype
url: https://developer.apple.com/documentation/coredata/nsfetchedresultschangetype
kind: enum
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSFetchedResultsChangeType

*Enumeration*

Constants that specify the possible types of changes that are reported.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
enum NSFetchedResultsChangeType
```

## Topics

### Constants

- [`NSFetchedResultsChangeType.insert`](nsfetchedresultschangetype/insert.md) — Specifies that an object was inserted.
- [`NSFetchedResultsChangeType.delete`](nsfetchedresultschangetype/delete.md) — Specifies that an object was deleted.
- [`NSFetchedResultsChangeType.move`](nsfetchedresultschangetype/move.md) — Specifies that an object was moved.
- [`NSFetchedResultsChangeType.update`](nsfetchedresultschangetype/update.md) — Specifies that an object was changed.

### Initializers

- [`init(rawValue:)`](nsfetchedresultschangetype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Responding to Changes

- [`NSFetchedResultsControllerDelegate`](nsfetchedresultscontrollerdelegate.md) — A delegate protocol that describes the methods that the associated fetched results controller calls when the fetch results change.
- [`NSFetchedResultsSectionInfo`](nsfetchedresultssectioninfo.md) — A protocol that defines the interface for section objects vended by a fetched results controller.
- [`NSFetchRequestResultType`](nsfetchrequestresulttype.md) — Constants that specify the possible result types a fetch request can return.
