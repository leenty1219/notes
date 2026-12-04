---
title: "FileSource"
path: /documentation/corespotlight/filesource
url: https://developer.apple.com/documentation/corespotlight/filesource
kind: struct
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# FileSource

*Structure*

A search source that retrieves indexed metadata from files and directories visible to Spotlight.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
struct FileSource
```

## Mentioned in

- [Making your indexed content available to Foundation Models](making-your-indexed-content-available-to-foundation-models.md)

## Overview

Use this type to search the metadata of your app’s custom file types. Configure the source with one or more directories for the tool to search. During a query, the Spotlight considers only the previously indexed files in those directories. When it finds a match, the tool delivers the item and any attributes you specify in the [`fetchAttributes`](filesource/fetchattributes.md) property to the model for consideration.

For more information about indexing your app’s files, see [`CSImportExtension`](csimportextension.md).

## Topics

### Creating a file source

- [`init(fetchAttributes:)`](filesource/init(fetchattributes_)~1743ed.md)

### Configuring the search options

- [`fetchAttributes`](filesource/fetchattributes.md) — The attributes to fetch for each file or directory and provide to the model.
- [`scopes`](filesource/scopes.md) — The directories to search.
- [`maximumResultCount`](filesource/maximumresultcount.md) — The maximum number of results to retrieve from this source.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data sources

- [`SearchSource`](searchsource.md) — A source of data for Spotlight to search.
- [`CoreSpotlightSource`](corespotlightsource.md) — A search source that retrieves data from the app’s Spotlight index.
- [`SearchableItemAttribute`](searchableitemattribute.md) — An attribute from a content item that the Spotlight search tool can include in search results.
