---
title: "AppSchema.BrowserEntity"
path: /documentation/appintents/appschema/browserentity
url: https://developer.apple.com/documentation/appintents/appschema/browserentity
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# AppSchema.BrowserEntity

*Protocol*

Identifies entity schemas in the browser domain.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
protocol BrowserEntity : AppSchema.Kind
```

## Topics

### Instance Properties

- [`bookmark`](browserentity/bookmark.md) — An entity schema for a bookmark.
- [`readingListItem`](browserentity/readinglistitem.md) — An entity schema for a reading list item.
- [`tab`](browserentity/tab.md) — An entity schema for a tab.
- [`tabGroup`](browserentity/tabgroup.md) — An entity schema for a tab group.
- [`window`](browserentity/window.md) — An entity schema for a window.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Entity`](entity.md)

## See Also

### Content and parameter types

- [`bookmark`](browserentity/bookmark.md) — An entity schema for a bookmark.
- [`readingListItem`](browserentity/readinglistitem.md) — An entity schema for a reading list item.
- [`tab`](browserentity/tab.md) — An entity schema for a tab.
- [`tabGroup`](browserentity/tabgroup.md) — An entity schema for a tab group.
- [`window`](browserentity/window.md) — An entity schema for a window.
