---
title: "SpotlightSearchTool.ContentDomain.VisualMedia"
path: /documentation/corespotlight/spotlightsearchtool/contentdomain/visualmedia-swift.struct
url: https://developer.apple.com/documentation/corespotlight/spotlightsearchtool/contentdomain/visualmedia-swift.struct
kind: struct
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# SpotlightSearchTool.ContentDomain.VisualMedia

*Structure*

Attribute mapping for the visual media domain.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
struct VisualMedia
```

## Topics

### Configuring the domain

- [`init(people:description:location:date:)`](visualmedia-swift.struct/init(people_description_location_date_)~0e4840.md)

### Getting the domain attributes

- [`date`](visualmedia-swift.struct/date.md) — Attributes queried for the capture date. Default: [`contentCreationDate`](../../searchableitemattribute/contentcreationdate.md)
- [`description`](visualmedia-swift.struct/description.md) — Attributes queried for visual content description.
- [`location`](visualmedia-swift.struct/location.md) — Attributes queried for the location. Default: [`city`](../../searchableitemattribute/city.md)
- [`people`](visualmedia-swift.struct/people.md) — Attributes queried for people appearing in images/video. Default: [`identifier`](../../searchableitemattribute/identifier.md)

## Relationships

### Conforms To

- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the visual media domain

- [`visualMedia`](visualmedia-swift.type.property.md) — Photos, videos, and other visual content.
- [`visualMedia(_:)`](visualmedia(__)~6438b6.md) — Photos, videos, and other visual content with custom attribute mapping.
