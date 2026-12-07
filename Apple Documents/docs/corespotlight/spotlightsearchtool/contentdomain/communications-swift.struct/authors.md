---
title: "authors"
path: /documentation/corespotlight/spotlightsearchtool/contentdomain/communications-swift.struct/authors
url: https://developer.apple.com/documentation/corespotlight/spotlightsearchtool/contentdomain/communications-swift.struct/authors
kind: property
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# authors

*Instance Property*

Attributes queried for the author field. Default: [`authorNames`](../../../searchableitemattribute/authornames.md)

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
var authors: [SearchableItemAttribute]?
```

## See Also

### Getting the domain attributes

- [`received`](received.md) — Attributes queried for the received date field. Default: [`contentCreationDate`](../../../searchableitemattribute/contentcreationdate.md)
- [`recipients`](recipients.md) — Attributes queried for the recipient field. Default: [`recipientNames`](../../../searchableitemattribute/recipientnames.md)
- [`sent`](sent.md) — Attributes queried for the sent date field. Default: [`contentCreationDate`](../../../searchableitemattribute/contentcreationdate.md)
- [`topic`](topic.md) — Attributes queried for the subject/body field. Default: [`textContent`](../../../searchableitemattribute/textcontent.md)
