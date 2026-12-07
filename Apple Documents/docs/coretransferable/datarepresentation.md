---
title: "DataRepresentation"
path: /documentation/coretransferable/datarepresentation
url: https://developer.apple.com/documentation/coretransferable/datarepresentation
kind: struct
module: Core Transferable
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# DataRepresentation

*Structure*

A transfer representation for types that provide their own binary data conversion.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct DataRepresentation<Item> where Item : Transferable
```

## Mentioned in

- [Choosing a transfer representation for a model type](choosing-a-transfer-representation-for-a-model-type.md)

## Overview

Use this transfer representation if your model is stored in memory. For example, a drawing app might have a notion of a *layer* that can be converted to and from a custom binary data format and also converted to the PNG image type:

```swift
struct ImageDocumentLayer {
    init(data: Data) throws { }
    func data() -> Data { Data() }
    func pngData() -> Data { Data() }
}
```

You can provide multiple transfer representations for a model type, even if the transfer representation types are the same. The following shows the `ImageDocumentLayer` structure conforming to `Transferable` with two [`DataRepresentation`](datarepresentation.md) instances composed together:

```swift
extension ImageDocumentLayer: Transferable {
    static var transferRepresentation: some TransferRepresentation {
        DataRepresentation(contentType: .layer) { layer in
            layer.data()
        } importing: { data in
            try ImageDocumentLayer(data: data)
        }
        DataRepresentation(exportedContentType: .png) { layer in
            layer.pngData()
        }
    }
}
```

The example drawing app’s custom transfer representation comes first so that apps that know about the custom transfer representation can use it. The second transfer representation offers export compatibility with other apps that work with PNG images.

Avoid registering data with the `UTType.data` content type. Instead, choose a content type that best describes the data structure. For example, register PDF data with `UTType.pdf` so the data can be dragged, shared, or imported to apps that support that data type:

```swift
  struct PDFDocument: Transferable {
      var pdfData: Data

      static var transferRepresentation: some TransferRepresentation {
          DataRepresentation(contentType: .pdf) { pdfDocument in
              pdfDocument.pdfData
          } importing: { data in
              PDFDocument(pdfData: data)
      }
  }
```

> **Tip**
>
> If a type conforms to `Codable`, [`CodableRepresentation`](codablerepresentation.md) might be a more convenient choice than `DataRepresentation`.

## Topics

### Creating a transfer representation

- [`init(contentType:exporting:importing:)`](datarepresentation/init(contenttype_exporting_importing_)~41a908.md) — Creates a representation that allows transporting an item as binary data.
- [`init(importedContentType:importing:)`](datarepresentation/init(importedcontenttype_importing_)~891710.md) — Creates a representation that allows importing an item as binary data.
- [`init(exportedContentType:exporting:)`](datarepresentation/init(exportedcontenttype_exporting_)~c0e6f5.md) — Creates a representation that allows exporting an item as binary data.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`TransferRepresentation`](transferrepresentation.md) — A declarative description of the process of importing and exporting a transferable item.

## See Also

### Data transfer

- [`CodableRepresentation`](codablerepresentation.md) — A transfer representation for types that participate in Swift’s protocols for encoding and decoding.
