---
title: "stopSpotlightIndexing()"
path: /documentation/coredata/nscoredatacorespotlightdelegate/stopspotlightindexing()
url: https://developer.apple.com/documentation/coredata/nscoredatacorespotlightdelegate/stopspotlightindexing()
kind: method
module: Core Data
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+"
---

# stopSpotlightIndexing()

*Instance Method*

Stops the indexing of the store’s entities.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+

```swift
func stopSpotlightIndexing()
```

## Discussion

After you call this method, the delegate no longer posts notifications about index changes.

## See Also

### Managing the Index

- [`attributeSet(for:)`](attributeset(for_)~6e6c6e.md) — Returns the searchable attributes for the specified managed object.
- [`deleteSpotlightIndex(completionHandler:)`](deletespotlightindex(completionhandler_)~33e927.md) — Deletes all searchable items from the configured index.
- [`startSpotlightIndexing()`](startspotlightindexing().md) — Starts the indexing of the store’s entities.
