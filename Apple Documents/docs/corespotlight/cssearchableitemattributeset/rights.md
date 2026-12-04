---
title: "rights"
path: /documentation/corespotlight/cssearchableitemattributeset/rights
url: https://developer.apple.com/documentation/corespotlight/cssearchableitemattributeset/rights
kind: property
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# rights

*Instance Property*

A link to information about the rights held in and over the media.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
var rights: String? { get set }
```

## Discussion

Typically, this property contains a rights management statement for the media, or references a service that provides such information. Rights information often encompasses Intellectual Property Rights (IPR), copyright, and various property rights. If the `rights` property is absent, no assumptions can be made about the status of these and other rights with respect to the media.

## See Also

### Describing media

- [`comment`](comment.md) — A comment related to the media file.
- [`contentCreationDate`](contentcreationdate.md) — The creation date of an edited or optimized version of the song or composition.
- [`contentModificationDate`](contentmodificationdate.md) — The date on which the contents of the file was last modified.
- [`contentSources`](contentsources.md) — An array of sources from which the media was obtained.
- [`copyright`](copyright.md) — The copyright date of the content.
- [`downloadedDate`](downloadeddate.md) — The most recent date on which the file was downloaded or received.
- [`editors`](editors.md) — A list of editors who have worked on the file.
- [`lastUsedDate`](lastuseddate.md) — The date on which the file was last used.
- [`participants`](participants.md) — A list of people who are visible in an image or movie or written about in a document.
- [`projects`](projects.md) — A list of projects of which this file is a part.
- [`addedDate`](addeddate.md) — The date on which the item was moved into its current location.
- [`codecs`](codecs.md) — The codecs used to encode/decode the media.
- [`contactKeywords`](contactkeywords.md) — A list of contacts who are associated with the content in some way, not including the author.
- [`deliveryType`](deliverytype.md) — The delivery type of the file.
- [`duration`](duration.md) — The duration (if appropriate) of the content of the file, in seconds.
