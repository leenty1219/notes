---
title: "SpotlightSearchTool.ContentDomain.Documents"
path: /documentation/corespotlight/spotlightsearchtool/contentdomain/documents-swift.struct
url: https://developer.apple.com/documentation/corespotlight/spotlightsearchtool/contentdomain/documents-swift.struct
kind: struct
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# SpotlightSearchTool.ContentDomain.Documents

*Structure*

Attribute mapping for the documents domain.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
struct Documents
```

## Topics

### Configuring the domain

- [`init(authors:keywords:created:modified:)`](documents-swift.struct/init(authors_keywords_created_modified_)~732df1.md)

### Getting the domain attributes

- [`authors`](documents-swift.struct/authors.md) — Attributes queried for document authors. Default: [`authorNames`](../../searchableitemattribute/authornames.md)
- [`created`](documents-swift.struct/created.md) — Attributes queried for the creation date. Default: [`contentCreationDate`](../../searchableitemattribute/contentcreationdate.md)
- [`keywords`](documents-swift.struct/keywords.md) — Attributes queried for content keywords. Default: [`textContent`](../../searchableitemattribute/textcontent.md)
- [`modified`](documents-swift.struct/modified.md) — Attributes queried for the modified date. Default: [`contentModificationDate`](../../searchableitemattribute/contentmodificationdate.md)

## Relationships

### Conforms To

- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the documents domain

- [`documents`](documents-swift.type.property.md) — Documents, notes, and text-heavy content.
- [`documents(_:)`](documents(__)~7fd209.md) — Documents, notes, and text-heavy content with custom attribute mapping.
