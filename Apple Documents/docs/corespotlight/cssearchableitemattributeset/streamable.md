---
title: "streamable"
path: /documentation/corespotlight/cssearchableitemattributeset/streamable
url: https://developer.apple.com/documentation/corespotlight/cssearchableitemattributeset/streamable
kind: property
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# streamable

*Instance Property*

A value that indicates if the content is prepared for streaming.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
var streamable: NSNumber? { get set }
```

## Discussion

When the value of this property is 0, the content is not prepared for streaming; when the value is 1, it is prepared for streaming.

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
