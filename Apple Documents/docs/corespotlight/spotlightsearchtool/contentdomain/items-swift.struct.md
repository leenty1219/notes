---
title: "SpotlightSearchTool.ContentDomain.Items"
path: /documentation/corespotlight/spotlightsearchtool/contentdomain/items-swift.struct
url: https://developer.apple.com/documentation/corespotlight/spotlightsearchtool/contentdomain/items-swift.struct
kind: struct
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# SpotlightSearchTool.ContentDomain.Items

*Structure*

Attribute mapping for the items domain.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
struct Items
```

## Topics

### Configuring the domain

- [`init(title:text:created:modified:)`](items-swift.struct/init(title_text_created_modified_)~1ec9a3.md)

### Getting the domain attributes

- [`created`](items-swift.struct/created.md) — Attributes queried for the creation date. Default: [`contentCreationDate`](../../searchableitemattribute/contentcreationdate.md)
- [`modified`](items-swift.struct/modified.md) — Attributes queried for the modified date. Default: [`contentModificationDate`](../../searchableitemattribute/contentmodificationdate.md)
- [`text`](items-swift.struct/text.md) — Attributes queried for content keywords. Default: [`textContent`](../../searchableitemattribute/textcontent.md)
- [`title`](items-swift.struct/title.md) — Attributes queried for the item title. Default: [`title`](../../searchableitemattribute/title.md)

## Relationships

### Conforms To

- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the items domain

- [`items`](items-swift.type.property.md) — Any items with title, text, and dates.
- [`items(_:)`](items(__)~6a5ca5.md) — Any items with title, text, and dates with custom attribute mapping.
