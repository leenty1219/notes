---
title: "deleteSpotlightIndex(completionHandler:)"
path: /documentation/coredata/nscoredatacorespotlightdelegate/deletespotlightindex(completionhandler:)
url: https://developer.apple.com/documentation/coredata/nscoredatacorespotlightdelegate/deletespotlightindex(completionhandler:)
kind: method
module: Core Data
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# deleteSpotlightIndex(completionHandler:)

*Instance Method*

Deletes all searchable items from the configured index.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
func deleteSpotlightIndex(completionHandler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func deleteSpotlightIndex() async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Discussion

The closure returns no value and takes only a single parameter, which is an error object that contains information about issues preventing the deletion of searchable items, or `nil` if Core Spotlight successfully deletes all searchable items.

Depending on the cause of the issue, an error can originate from Core Data or from Core Spotlight. Make sure your app can handle both scenarios.

> **Note**
>
>  You must call [`stopSpotlightIndexing()`](stopspotlightindexing().md) before you call this method; otherwise, Core Data immediately recreates the index.

## See Also

### Managing the Index

- [`attributeSet(for:)`](attributeset(for_)~6e6c6e.md) — Returns the searchable attributes for the specified managed object.
- [`startSpotlightIndexing()`](startspotlightindexing().md) — Starts the indexing of the store’s entities.
- [`stopSpotlightIndexing()`](stopspotlightindexing().md) — Stops the indexing of the store’s entities.
