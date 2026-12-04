---
title: "attributeSet(for:)"
path: /documentation/coredata/nscoredatacorespotlightdelegate/attributeset(for:)
url: https://developer.apple.com/documentation/coredata/nscoredatacorespotlightdelegate/attributeset(for:)
kind: method
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+"
---

# attributeSet(for:)

*Instance Method*

Returns the searchable attributes for the specified managed object.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+

```swift
func attributeSet(for object: NSManagedObject) -> CSSearchableItemAttributeSet?
```

## Parameters

- `object`: The managed object to index.

## Return Value

An instance of [`CSSearchableItemAttributeSet`](../../corespotlight/cssearchableitemattributeset.md) that provides the searchable item’s attributes.

## Discussion

> **Important**
>
>  If you enable [`isIndexedBySpotlight`](../nspropertydescription/isindexedbyspotlight.md) on a property description that describes a relationship, override this method and return the necessary set of attributes. Core Data doesn’t automatically infer indexable information for relationships.

To prevent Core Spotlight from indexing a specific managed object, override this method and return `nil` for that object.

## See Also

### Managing the Index

- [`deleteSpotlightIndex(completionHandler:)`](deletespotlightindex(completionhandler_)~33e927.md) — Deletes all searchable items from the configured index.
- [`startSpotlightIndexing()`](startspotlightindexing().md) — Starts the indexing of the store’s entities.
- [`stopSpotlightIndexing()`](stopspotlightindexing().md) — Stops the indexing of the store’s entities.
