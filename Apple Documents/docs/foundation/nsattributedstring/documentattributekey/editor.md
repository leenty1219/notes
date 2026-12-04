---
title: "editor"
path: /documentation/foundation/nsattributedstring/documentattributekey/editor
url: https://developer.apple.com/documentation/foundation/nsattributedstring/documentattributekey/editor
kind: property
module: Foundation
platforms: "macOS 10.0+"
---

# editor

*Type Property*

The name of person who last edited the document.

**Availability:** macOS 10.0+

```swift
static let editor: NSAttributedString.DocumentAttributeKey
```

## Discussion

The value of this attribute is an [`NSString`](../../nsstring.md) object containing name of person who last edited the document.

## See Also

### Getting document metadata keys

- [`author`](author.md) — The author of the document.
- [`category`](category.md) — The document’s category.
- [`characterEncoding`](characterencoding.md) — The string encoding for the document.
- [`cocoaVersionDocumentAttribute`](cocoaversiondocumentattribute.md) — The version of Cocoa that created the file.
- [`comment`](comment.md) — The document comments.
- [`company`](company.md) — The company or organization name associated with the document.
- [`converted`](converted.md) — A value that indicates whether a filter service converted the file.
- [`copyright`](copyright.md) — The document’s copyright information.
- [`creationTime`](creationtime.md) — The creation date of the document.
- [`keywords`](keywords.md) — The document keywords.
- [`manager`](manager.md) — The name of the author’s manager.
- [`modificationTime`](modificationtime.md) — The modification date of the document.
- [`readOnly`](readonly.md) — An indication of whether the document is read-only.
- [`subject`](subject.md) — The subject of the document.
- [`title`](title.md) — The document title.
