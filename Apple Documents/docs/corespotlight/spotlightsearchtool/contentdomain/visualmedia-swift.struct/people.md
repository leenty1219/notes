---
title: "people"
path: /documentation/corespotlight/spotlightsearchtool/contentdomain/visualmedia-swift.struct/people
url: https://developer.apple.com/documentation/corespotlight/spotlightsearchtool/contentdomain/visualmedia-swift.struct/people
kind: property
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# people

*Instance Property*

Attributes queried for people appearing in images/video. Default: [`identifier`](../../../searchableitemattribute/identifier.md)

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
var people: [SearchableItemAttribute]?
```

## See Also

### Getting the domain attributes

- [`date`](date.md) — Attributes queried for the capture date. Default: [`contentCreationDate`](../../../searchableitemattribute/contentcreationdate.md)
- [`description`](description.md) — Attributes queried for visual content description.
- [`location`](location.md) — Attributes queried for the location. Default: [`city`](../../../searchableitemattribute/city.md)
