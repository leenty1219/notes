---
title: "init(_:)"
path: /documentation/coregraphics/cgpdfdocument/init(_:)-2gtsd
url: https://developer.apple.com/documentation/coregraphics/cgpdfdocument/init(_:)-2gtsd
kind: init
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# init(_:)

*Initializer*

Creates a Core Graphics PDF document using data specified by a URL.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
init?(_ url: CFURL)
```

## Parameters

- `url`: The URL address at which the PDF document data is located.

## Return Value

A new Core Graphics PDF document, or `NULL` if a document could not be created. In Objective-C, you’re responsible for releasing the object using [`CGPDFDocumentRelease`](../cgpdfdocumentrelease.md).

## Discussion

Distributing individual pages of a PDF document to separate threads is not supported. If you want to use threads, consider creating a separate document for each thread and operating on a block of pages per thread.

## See Also

### Creating PDF Documents

- [`init(_:)`](init(__)-gbq6~539665.md) — Creates a Core Graphics PDF document using a data provider.
