---
title: "SearchSource"
path: /documentation/corespotlight/searchsource
url: https://developer.apple.com/documentation/corespotlight/searchsource
kind: struct
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# SearchSource

*Structure*

A source of data for Spotlight to search.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
struct SearchSource
```

## Overview

When configuring the search tool, use this type to specify whether to retrieve data from the app’s Spotlight index or from files at the specified locations. Each of the sources sets the scope of the search, along with other parameters.

## Topics

### Searching a Spotlight index

- [`coreSpotlight`](searchsource/corespotlight.md) — A source that retrieves data from the app’s Spotlight index.
- [`coreSpotlight(_:)`](searchsource/corespotlight(__)~c8ad3d.md) — Returns a source that retrieves data from the app’s Spotlight index.

### Searching files and directories

- [`files`](searchsource/files.md) — A source that retrieves data from the files and directories you specify.
- [`files(_:)`](searchsource/files(__)~70344e.md) — Returns a source that retrieves data from the files and directories you specify.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data sources

- [`CoreSpotlightSource`](corespotlightsource.md) — A search source that retrieves data from the app’s Spotlight index.
- [`FileSource`](filesource.md) — A search source that retrieves indexed metadata from files and directories visible to Spotlight.
- [`SearchableItemAttribute`](searchableitemattribute.md) — An attribute from a content item that the Spotlight search tool can include in search results.
