---
title: "CGPDFDocument"
path: /documentation/coregraphics/cgpdfdocument
url: https://developer.apple.com/documentation/coregraphics/cgpdfdocument
kind: class
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGPDFDocument

*Class*

A document that contains PDF (Portable Document Format) drawing information.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CGPDFDocument
```

## Overview

PDF provides an efficient format for cross-platform exchange of documents with rich content. PDF files can contain multiple pages of images and text. A PDF document object contains all the information relating to a PDF document, including its catalog and contents.

Note that PDF documents may be encrypted, and that some operations may be restricted until a valid password is supplied—see the functions listed in [Working with an Encrypted PDF Document](cgpdfdocument.md#Working-with-an-Encrypted-PDF-Document).  Core Graphics also supports decrypting encrypted documents.

Core Graphics can both display and generate files that are compliant with the PDF standard.

## Topics

### Creating PDF Documents

- [`init(_:)`](cgpdfdocument/init(__)-gbq6~539665.md) — Creates a Core Graphics PDF document using a data provider.
- [`init(_:)`](cgpdfdocument/init(__)-2gtsd~0fe1c6.md) — Creates a Core Graphics PDF document using data specified by a URL.

### Examining a PDF Document

- [`catalog`](cgpdfdocument/catalog.md) — Returns the document catalog of a Core Graphics PDF document.
- [`fileIdentifier`](cgpdfdocument/fileidentifier.md) — Gets the file identifier for a PDF document.
- [`info`](cgpdfdocument/info.md) — Gets the information dictionary for a PDF document.
- [`numberOfPages`](cgpdfdocument/numberofpages.md) — Returns the number of pages in a PDF document.
- [`getVersion(majorVersion:minorVersion:)`](cgpdfdocument/getversion(majorversion_minorversion_)~c5d9a3.md) — Returns the major and minor version numbers of a Core Graphics PDF document.
- [`page(at:)`](cgpdfdocument/page(at_)~e9b950.md) — Returns a page from a Core Graphics PDF document.

### Working with an Encrypted PDF Document

- [`isEncrypted`](cgpdfdocument/isencrypted.md) — Returns whether the specified PDF file is encrypted.
- [`allowsCopying`](cgpdfdocument/allowscopying.md) — Returns whether the specified PDF document allows copying.
- [`allowsPrinting`](cgpdfdocument/allowsprinting.md) — Returns whether a PDF document allows printing.
- [`isUnlocked`](cgpdfdocument/isunlocked.md) — Returns whether the specified PDF document is currently unlocked.
- [`unlockWithPassword(_:)`](cgpdfdocument/unlockwithpassword(__)~bd9a41.md) — Unlocks an encrypted PDF document when a valid password is supplied.

### Working with Core Foundation Types

- [`typeID`](cgpdfdocument/typeid.md) — Returns the type identifier for Core Graphics PDF documents.

### Abstract Types for PDF Document Content

- [`CGPDFPage`](cgpdfpage.md) — A type that represents a page in a PDF document.
- [CGPDFArray](cgpdfarray.md) — An array structure within a PDF document.
- [CGPDFObject](cgpdfobject.md) — An object representing content within a PDF document.
- [CGPDFStream](cgpdfstream.md) — A stream or sequence of data bytes in a PDF document.
- [CGPDFString](cgpdfstring.md) — A text string in a PDF document.
- [CGPDFScanner](cgpdfscanner.md) — A parser object for handling content and operators in a PDF content stream.
- [CGPDFDictionary](cgpdfdictionary.md) — A dictionary structure within a PDF document.
- [CGPDFContentStream](cgpdfcontentstream.md) — A representation of one or more content data streams in a PDF page.
- [CGPDFOperatorTable](cgpdfoperatortable.md) — A set of callback functions for operators used when scanning content in a PDF document.

### Instance Properties

- [`accessPermissions`](cgpdfdocument/accesspermissions.md)
- [`outline`](cgpdfdocument/outline.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
