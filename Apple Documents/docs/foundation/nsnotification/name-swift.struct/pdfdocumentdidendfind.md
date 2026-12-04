---
title: "PDFDocumentDidEndFind"
path: /documentation/foundation/nsnotification/name-swift.struct/pdfdocumentdidendfind
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/pdfdocumentdidendfind
kind: property
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 11.0+, visionOS 1.0+"
---

# PDFDocumentDidEndFind

*Type Property*

A notification that the document finished a find operation.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 11.0+, visionOS 1.0+

```swift
static let PDFDocumentDidEndFind: NSNotification.Name
```

## Discussion

The document posts this notification when [`findString(_:withOptions:)`](../../../pdfkit/pdfdocument/findstring(__withoptions_)~696faa.md) returns.

The [`beginFindString(_:withOptions:)`](../../../pdfkit/pdfdocument/beginfindstring(__withoptions_)~6ae2db.md) method returns immediately, so this notification is posted when the “find” operation is finished.

You can use this notification to know when to close or hide a progress bar.

The notification object is the `PDFDocument` object itself.

## See Also

### PDFKit

- [`PDFDocumentDidBeginFind`](pdfdocumentdidbeginfind.md) — A notification that the document began a find operation.
- [`PDFDocumentDidBeginPageFind`](pdfdocumentdidbeginpagefind.md) — A notification that a find operation begins working on a new page of a document.
- [`PDFDocumentDidBeginPageWrite`](pdfdocumentdidbeginpagewrite.md) — A notification that a write operation begins working on a page in a document.
- [`PDFDocumentDidBeginWrite`](pdfdocumentdidbeginwrite.md) — A notification that a write operation begins working on a document.
- [`PDFDocumentDidEndPageFind`](pdfdocumentdidendpagefind.md) — A notification that a find operation finishes working on a page in a document.
- [`PDFDocumentDidEndPageWrite`](pdfdocumentdidendpagewrite.md) — A notification that a write operation finishes working on a page in a document.
- [`PDFDocumentDidEndWrite`](pdfdocumentdidendwrite.md) — A notification that a write operation finishes working on a document.
- [`PDFDocumentDidFindMatch`](pdfdocumentdidfindmatch.md) — A notification that a string match is found in a document.
- [`PDFDocumentDidUnlock`](pdfdocumentdidunlock.md) — A notification that a document unlocked.
- [`PDFThumbnailViewDocumentEdited`](pdfthumbnailviewdocumentedited.md)
- [`PDFViewAnnotationHit`](pdfviewannotationhit.md) — A notification posted when the user clicks on an annotation.
- [`PDFViewAnnotationWillHit`](pdfviewannotationwillhit.md) — A notification posted before the user clicks an annotation.
- [`PDFViewChangedHistory`](pdfviewchangedhistory.md) — A notification posted when the page history changes.
- [`PDFViewCopyPermission`](pdfviewcopypermission.md) — A notification posted when the user attempts to copy to the pasteboard without the appropriate permissions.
- [`PDFViewDisplayBoxChanged`](pdfviewdisplayboxchanged.md) — A notification posted when the display box has changed.
